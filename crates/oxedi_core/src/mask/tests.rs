use std::error::Error;

use proptest::prelude::*;

use super::*;
use crate::spec::test_support::nested;
use crate::spec::{TableKind, TableSet};

const KEY: &[u8] = b"0123456789abcdef";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn hmac_matches_rfc_4231_case_1() {
    let out = hmac_sha256(&[0x0b; 20], b"Hi There");
    assert_eq!(
        hex(&out),
        "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
    );
}

#[test]
fn hmac_matches_rfc_4231_case_2() {
    let out = hmac_sha256(b"Jefe", b"what do ya want for nothing?");
    assert_eq!(
        hex(&out),
        "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
    );
}

#[test]
fn hmac_matches_rfc_4231_case_4() {
    let key: Vec<u8> = (1..=25).collect();
    let out = hmac_sha256(&key, &[0xcd; 50]);
    assert_eq!(
        hex(&out),
        "82558a389a443c0ea4cc819899f2083a85f0faa3e578f8077a2e3ff46729665b"
    );
}

#[test]
fn hmac_matches_rfc_4231_case_6() {
    let out = hmac_sha256(
        &[0xaa; 131],
        b"Test Using Larger Than Block-Size Key - Hash Key First",
    );
    assert_eq!(
        hex(&out),
        "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54"
    );
}

#[test]
fn text_is_the_head_of_the_keyed_digest() {
    let mask = Mask::new(KEY, DateMode::Year).unwrap();
    let full = hmac_sha256(KEY, b"id\0PCN1001");
    assert_eq!(
        std::str::from_utf8(&mask.text(Phi::Id, b"PCN1001")).unwrap(),
        hex(&full[..8])
    );
    assert_ne!(
        mask.text(Phi::Name, b"PCN1001"),
        mask.text(Phi::Id, b"PCN1001")
    );
}

#[test]
fn text_is_deterministic_and_key_sensitive() {
    let a = Mask::new(KEY, DateMode::Year).unwrap();
    let b = Mask::new(b"fedcba9876543210", DateMode::Year).unwrap();
    assert_eq!(a.text(Phi::Id, b"x"), a.text(Phi::Id, b"x"));
    assert_ne!(a.text(Phi::Id, b"x"), b.text(Phi::Id, b"x"));
}

/// The draw in `-182..=182` worked out here from the formula, with the
/// crates directly.
fn drawn(key: &[u8], seed: &[u8]) -> i32 {
    use hmac::{Hmac, KeyInit, Mac};
    let mut mac = Hmac::<sha2::Sha256>::new_from_slice(key).unwrap();
    mac.update(b"shift\0");
    mac.update(seed);
    let digest = mac.finalize().into_bytes();
    let head = u32::from_be_bytes([digest[0], digest[1], digest[2], digest[3]]);
    i32::try_from(head % 365).unwrap() - 182
}

/// The shift from the draw: a draw of 0 days moves by 183 instead.
fn expected_shift(key: &[u8], seed: &[u8]) -> i32 {
    match drawn(key, seed) {
        0 => 183,
        days => days,
    }
}

#[test]
fn shift_days_matches_the_formula_for_two_known_pairs() {
    let cases: [(&[u8], &[u8], i32); 2] =
        [(KEY, b"PAT1001", -26), (b"oxedi-test-key-1", b"CLM-2", 4)];
    for (key, seed, pinned) in cases {
        let mask = Mask::new(key, DateMode::Shift).unwrap();
        assert_eq!(expected_shift(key, seed), pinned);
        assert_eq!(mask.shift_days(seed), pinned);
    }
}

/// `SEED-266` is the first `SEED-<n>` whose draw under `KEY` is 0, found by
/// counting `n` up from 0 with [`drawn`].
#[test]
fn a_seed_that_draws_zero_moves_by_183_days() {
    let mask = Mask::new(KEY, DateMode::Shift).unwrap();
    assert_eq!(drawn(KEY, b"SEED-266"), 0);
    assert_eq!(mask.shift_days(b"SEED-266"), 183);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4096))]
    #[test]
    fn shift_stays_in_range_and_is_never_zero(seed in proptest::collection::vec(any::<u8>(), 0..32)) {
        let mask = Mask::new(KEY, DateMode::Shift).unwrap();
        let d = mask.shift_days(&seed);
        prop_assert!((-182..=183).contains(&d));
        prop_assert_ne!(d, 0);
        prop_assert_eq!(d, mask.shift_days(&seed));
        prop_assert_eq!(d, expected_shift(KEY, &seed));
    }
}

#[test]
fn short_key_and_date_mode_errors() {
    assert_eq!(
        Mask::new(&[0; 15], DateMode::Year).unwrap_err(),
        MaskError::ShortKey { length: 15 }
    );
    assert!(Mask::new(&[0; 16], DateMode::Year).is_ok());
    assert_eq!(
        DateMode::parse("month").unwrap_err(),
        MaskError::UnknownDateMode {
            given: "month".into()
        }
    );
    assert_eq!(DateMode::parse("shift").unwrap(), DateMode::Shift);
}

#[test]
fn debug_hides_the_key() {
    let mask = Mask::new(KEY, DateMode::Year).unwrap();
    assert_eq!(
        format!("{mask:?}"),
        "Mask { key: <16 bytes>, dates: Year, show: 0, hide: 0 }"
    );
}

/// One table `t` with a text column `a` and a date column `b`.
fn small() -> Spec {
    Spec::from_json(
        r#"{"name":"t","loops":{"A":{"trigger":{"segment":"AA"}}},
        "segments":{"AA":{"elements":{"1":{"name":"a","type":"AN"},"2":{"name":"b","type":"DT"}}}},
        "tables":{"t":{"loops":["A"],"columns":{"a":{"segment":"AA","element":1},
            "b":{"segment":"AA","element":2}}}}}"#,
    )
    .unwrap()
}

/// The error of listing `show` and `hide` against `spec`.
fn refused(spec: &Spec, show: &[&str], hide: &[&str]) -> ColumnListError {
    let mask = Mask::new(KEY, DateMode::Year).unwrap();
    mask.with_columns(spec, show, hide).unwrap_err()
}

#[test]
fn column_list_errors_display_their_reason() {
    let spec = small();
    let tables: Vec<String> = spec
        .tables_of(TableSet::All)
        .unwrap()
        .iter()
        .filter(|def| matches!(def.kind, TableKind::Declared | TableKind::Automatic))
        .map(|def| format!("{:?}", def.name))
        .collect();
    assert!(!tables.contains(&"\"edges\"".to_owned()));
    let cases: [(&Spec, &[&str], &[&str], String); 6] = [
        (&spec, &["t"], &[], r#"mask column "t" is not written as table.column; write its table, a dot and its column, as "t.a""#.into()),
        (&nested(), &[], &["a"], r#"mask column "a" is not written as table.column; the spec has no table with a column to list"#.into()),
        (&spec, &["u.a"], &[], format!(r#"mask column "u.a": the spec has no table "u"; name one of its tables: {}"#, tables.join(", "))),
        (&spec, &[], &["edges.parent"], r#"mask column "edges.parent": table "edges" cannot be listed, as it holds the structure of the file, not its data; list a column of a declared or automatic table"#.into()),
        (&spec, &["t.z"], &[], r#"mask column "t.z": table "t" has no column "z"; name one of its columns: "row", "segment", "a", "b""#.into()),
        (&spec, &["t.a", "t.b"], &["t.a"], r#"mask column "t.a" is listed both to show and to hide; keep it in one list"#.into()),
    ];
    for (spec, show, hide, text) in cases {
        let error = refused(spec, show, hide);
        assert_eq!(error.to_string(), text);
        assert!(error.source().is_none(), "{error}");
    }
}

#[test]
fn a_column_of_parties_cannot() {
    let spec = Spec::builtin_835();
    for table in ["parties", "party_ids"] {
        let name = format!("{table}.name");
        assert_eq!(
            refused(&spec, &[&name], &[]).to_string(),
            format!(
                "mask column {name:?}: table {table:?} cannot be listed, as the codes of each row \
                 decide what a mask does with its columns; list a column of a declared or \
                 automatic table"
            )
        );
    }
}

#[test]
fn a_column_that_holds_structure_can_be_listed() {
    let mask = Mask::new(KEY, DateMode::Year).unwrap();
    let mask = mask
        .with_columns(&small(), &["t.row"], &["t.segment"])
        .unwrap();
    assert_eq!((mask.show_count(), mask.hide_count()), (1, 1));
}

#[test]
fn an_automatic_column_can_be_listed() {
    let spec = Spec::builtin_835();
    let automatic = spec.automatic_tables().unwrap();
    let def = automatic
        .iter()
        .find(|def| !def.columns.is_empty())
        .unwrap();
    let name = format!("{}.{}", def.name, def.columns[0].0);
    let mask = Mask::new(KEY, DateMode::Year).unwrap();
    let mask = mask.with_columns(&spec, &[], &[&name]).unwrap();
    assert_eq!((mask.show_count(), mask.hide_count()), (0, 1));
}

#[test]
fn the_key_never_appears_in_a_debug_print_or_an_error() {
    let key = b"SECRETKEYSECRETKEY";
    let secret = |text: &str| text.contains("SECRET") || text.contains(&hex(key));
    let mask = Mask::new(key, DateMode::Shift).unwrap();
    assert!(!secret(&format!("{mask:?}")));
    let listed = mask
        .clone()
        .with_columns(&small(), &["t.a"], &["t.b"])
        .unwrap();
    assert_eq!(
        format!("{listed:?}"),
        "Mask { key: <18 bytes>, dates: Shift, show: 1, hide: 1 }"
    );
    let error = mask.with_columns(&small(), &["t.z"], &[]).unwrap_err();
    assert!(!secret(&format!("{error} {error:?}")));
}

#[test]
fn display_short_key() {
    let e = MaskError::ShortKey { length: 15 };
    assert_eq!(
        e.to_string(),
        "the mask key must be at least 16 bytes long; got 15"
    );
    assert!(e.source().is_none());
}

#[test]
fn display_unknown_date_mode() {
    let e = MaskError::UnknownDateMode {
        given: "month".into(),
    };
    assert_eq!(
        e.to_string(),
        "the mask date mode must be \"year\", \"shift\" or \"keep\"; got \"month\""
    );
    assert!(e.source().is_none());
}

#[test]
fn date_mode_word_reads_back() {
    for (mode, word) in [
        (DateMode::Year, "year"),
        (DateMode::Shift, "shift"),
        (DateMode::Keep, "keep"),
    ] {
        assert_eq!(mode.word(), word);
        assert_eq!(DateMode::parse(mode.word()), Ok(mode));
    }
}

use oxedi_core::api::DateMode;

use oxedi_core::api::SegmentChoice;

use super::mask::{listing, mask_of};
use super::{
    MaskOption, SetOption, SpecOption, VersionOption, constant, macro_parameter, segment_range,
};
use crate::builtins::Builtins;
use crate::copy::{Kind, OptionValue};
use crate::error::ReadError;
use crate::packages::PackagesError;

#[test]
fn a_value_is_kept() {
    assert_eq!(
        constant("table_name", "claims".to_owned()).ok(),
        Some("claims".to_owned())
    );
}

#[test]
fn a_macro_parameter_is_refused_with_its_name() {
    let error = constant("version", "0_macro_parameterspinned.v".to_owned());
    assert!(matches!(
        error,
        Err(ReadError::MacroParameter { name: "version", ref parameter, ref value })
            if parameter.as_deref() == Some("v") && value == "0_macro_parameterspinned.v"
    ));
}

#[test]
fn the_parameter_is_the_part_after_the_one_dot() {
    assert_eq!(
        macro_parameter("0_macro_parametersm.x"),
        Some(Some("x".to_owned()))
    );
}

#[test]
fn more_dots_leave_the_parameter_unnamed() {
    assert_eq!(macro_parameter("0_macro_parametersm.a.b"), Some(None));
    let error = constant("table_name", "0_macro_parametersmy.macro.tbl".to_owned());
    assert!(matches!(
        error,
        Err(ReadError::MacroParameter {
            parameter: None,
            ..
        })
    ));
}

#[test]
fn a_value_is_not_a_macro_parameter() {
    assert_eq!(macro_parameter("claims"), None);
}

#[test]
fn the_prefix_without_a_qualified_name_is_a_value() {
    assert_eq!(
        constant("table_name", "0_macro_parameters".to_owned()).ok(),
        Some("0_macro_parameters".to_owned())
    );
}

#[test]
fn no_key_and_no_mode_is_no_mask() {
    assert!(matches!(mask_of(None, None), Ok(None)));
}

#[test]
fn a_key_alone_masks_dates_to_the_year() {
    let mask = mask_of(Some("oxedi-test-key-0".to_owned()), None)
        .ok()
        .flatten();
    assert_eq!(mask.map(|mask| mask.dates()), Some(DateMode::Year));
}

#[test]
fn a_key_with_a_mode_uses_the_mode() {
    let mask = mask_of(
        Some("oxedi-test-key-0".to_owned()),
        Some("shift".to_owned()),
    )
    .ok()
    .flatten();
    assert_eq!(mask.map(|mask| mask.dates()), Some(DateMode::Shift));
}

#[test]
fn a_mode_without_a_key_is_refused() {
    assert!(matches!(
        mask_of(None, Some("year".to_owned())),
        Err(ReadError::MaskDatesWithoutKey { ref dates }) if dates == "year"
    ));
}

#[test]
fn a_short_key_is_refused_naming_its_parameter() {
    assert!(matches!(
        mask_of(Some("short".to_owned()), None),
        Err(ReadError::Mask {
            name: "mask_key",
            ..
        })
    ));
}

#[test]
fn an_unknown_mode_is_refused_naming_its_parameter() {
    assert!(matches!(
        mask_of(
            Some("oxedi-test-key-0".to_owned()),
            Some("month".to_owned())
        ),
        Err(ReadError::Mask {
            name: "mask_dates",
            ..
        })
    ));
}

/// The mask of the test key listing `show` and `hide`.
fn listed(show: &[&str], hide: &[&str]) -> MaskOption {
    let names = |list: &[&str]| Some(list.iter().map(|name| (*name).to_owned()).collect());
    let mask = mask_of(Some("oxedi-test-key-0".to_owned()), None).unwrap();
    listing(mask, names(show), names(hide)).unwrap().unwrap()
}

#[test]
fn the_listed_columns_are_checked_against_the_spec() {
    let builtins = Builtins::load();
    let spec = builtins.fallback().spec();
    let mask = listed(&["claims.patient_last_name"], &["claims.claim_id"]).over(spec);
    let counts = mask.map(|mask| (mask.show_count(), mask.hide_count()));
    assert_eq!(counts.ok(), Some((1, 1)));
    let error = listed(&["claims.nope"], &[]).over(spec).unwrap_err();
    assert!(matches!(error, ReadError::MaskColumns { .. }));
    let text = error.to_string();
    assert!(
        text.starts_with(
            "read_x12: mask column \"claims.nope\": table \"claims\" has no column \"nope\"; \
             name one of its columns: "
        ),
        "{text}"
    );
}

#[test]
fn a_list_without_a_key_is_refused_naming_its_parameter() {
    let list = || Some(Vec::new());
    for (show, hide, given) in [
        (list(), None, "mask_show"),
        (None, list(), "mask_hide"),
        (list(), list(), "mask_show"),
    ] {
        assert!(matches!(
            listing(None, show, hide),
            Err(ReadError::MaskColumnsWithoutKey { name }) if name == given
        ));
    }
    assert!(matches!(listing(None, None, None), Ok(None)));
}

#[test]
fn packages_with_a_version_is_refused() {
    let files = || Some(vec!["a.json".to_owned()]);
    let result = SpecOption::of(
        SetOption::Fallback,
        VersionOption::Named("4010".to_owned()),
        files(),
    );
    assert!(matches!(
        result,
        Err(PackagesError::WithVersion { ref version }) if version == "4010"
    ));
    let set = SetOption::Named("837".to_owned());
    let result = SpecOption::of(set, VersionOption::FromFile, files());
    assert!(matches!(
        result,
        Err(PackagesError::WithTransaction { ref transaction }) if transaction == "837"
    ));
}

#[test]
fn a_set_alone_binds_its_first_built_in_and_a_text_no_built_in_covers_is_refused() {
    let set = SetOption::Named("837".to_owned());
    let alone = VersionOption::FromFile.identity(&set).unwrap();
    assert_eq!((alone.transaction, alone.version.text()), ("837", "5010"));
    assert_eq!(
        VersionOption::Named("5010".to_owned()).identity(&set),
        Ok(alone)
    );
    let default = VersionOption::FromFile.identity(&SetOption::Fallback);
    assert_eq!(default, Ok(oxedi_core::api::Identity::fallback()));
    let text = |set: &str, version: VersionOption| {
        let error = version
            .identity(&SetOption::Named(set.to_owned()))
            .unwrap_err();
        ReadError::UnknownBuiltin { source: error }.to_string()
    };
    assert_eq!(
        text("277", VersionOption::FromFile),
        "read_x12: no built-in spec covers transaction \"277\"; transaction must be one of \
         \"835\", \"837\""
    );
    assert_eq!(
        text("837", VersionOption::Named("4010".to_owned())),
        "read_x12: unknown version \"4010\" of transaction \"837\"; version must be one of \
         \"5010\""
    );
}

/// A STRUCT of the fields given, each an integer or, for `None`, a NULL.
fn fields(fields: &[(&str, Option<i128>)]) -> OptionValue {
    let value = |kind| OptionValue {
        kind,
        shown: String::new(),
    };
    let field = |(name, number): &(&str, Option<i128>)| {
        let kind = number.map_or(Kind::Null, Kind::Integer);
        ((*name).to_owned(), value(kind))
    };
    value(Kind::Struct(fields.iter().map(field).collect()))
}

#[test]
fn a_range_is_its_two_whole_numbers_in_any_order_and_anything_else_is_none() {
    let widest = i128::from(u32::MAX);
    let range = |first, count| Some(SegmentChoice::Range { first, count });
    let cases = [
        (vec![("first", Some(24)), ("count", Some(3))], range(24, 3)),
        (vec![("count", Some(3)), ("first", Some(24))], range(24, 3)),
        (
            vec![("first", Some(widest)), ("count", Some(0))],
            range(u32::MAX as usize, 0),
        ),
        (vec![], None),
        (vec![("first", Some(24))], None),
        (vec![("first", Some(24)), ("last", Some(25))], None),
        (
            vec![("first", Some(0)), ("count", Some(1)), ("step", Some(1))],
            None,
        ),
        (vec![("first", Some(-1)), ("count", Some(1))], None),
        (vec![("first", Some(0)), ("count", Some(widest + 1))], None),
        (vec![("first", Some(0)), ("count", None)], None),
    ];
    for (given, expected) in cases {
        assert_eq!(segment_range::of(&fields(&given)), expected, "{given:?}");
    }
    let mut whole = fields(&[]);
    whole.kind = Kind::Integer(24);
    assert_eq!(segment_range::of(&whole), None);
}

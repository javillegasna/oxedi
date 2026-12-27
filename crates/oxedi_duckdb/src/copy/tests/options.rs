use oxedi_core::api::{Delimiters, Envelope, GroupCode, TimeUnit};

use super::super::error::{CopyError, DelimitersError};
use super::super::options::{
    Kind, OptionValue, Settings, delimiters as struct_delimiters, parse_date, parse_time,
};
use crate::options::{BuiltinOption, SpecOption};

fn value(kind: Kind, shown: &str) -> OptionValue {
    OptionValue {
        kind,
        shown: shown.to_owned(),
    }
}

fn varchar(text: &str) -> OptionValue {
    value(Kind::Text(text.to_owned()), &format!("VARCHAR {text:?}"))
}

/// The required options, then `extra`.
fn given(extra: Vec<(&str, OptionValue)>) -> Vec<(String, OptionValue)> {
    let mut all = vec![
        ("sender_id", varchar("SENDER")),
        ("receiver_id", varchar("RECEIVER")),
        ("date", varchar("2024-01-02")),
        ("time", varchar("10:30")),
    ];
    all.extend(extra);
    all.into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}

fn error(extra: Vec<(&str, OptionValue)>) -> String {
    match Settings::parse(&given(extra)) {
        Ok(settings) => format!("parsed: {settings:?}"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn defaults_are_those_of_python() {
    let settings = Settings::parse(&given(Vec::new())).ok();
    let expected = Envelope::new("ZZ", "SENDER", "ZZ", "RECEIVER", 19_724, 37_800);
    assert_eq!(
        settings,
        Some(Settings {
            envelope: expected,
            spec: SpecOption::Builtin(BuiltinOption::default()),
        })
    );
}

#[test]
fn every_option_reaches_the_envelope() {
    let delimiters = value(
        Kind::Struct(vec![
            ("element".to_owned(), varchar("|")),
            ("repetition".to_owned(), varchar("!")),
            (
                "release".to_owned(),
                value(Kind::Bytes(b"?".to_vec()), "BLOB ?"),
            ),
        ]),
        "STRUCT {...}",
    );
    let settings = Settings::parse(&given(vec![
        ("sender_qualifier", varchar("01")),
        ("receiver_qualifier", varchar("14")),
        ("usage_indicator", varchar("T")),
        ("control_number", value(Kind::Integer(42), "INTEGER 42")),
        ("application_sender", varchar("APPS")),
        ("application_receiver", varchar("APPR")),
        ("delimiters", delimiters),
        ("line_break", value(Kind::Bool(true), "BOOLEAN true")),
        ("version", varchar("4010")),
        ("guide", varchar("X091A1")),
    ]))
    .ok();
    let mut expected = Envelope::new("01", "SENDER", "14", "RECEIVER", 19_724, 37_800);
    expected.usage_indicator = "T".to_owned();
    expected.control_number = 42;
    expected.application_sender = GroupCode::Given("APPS".to_owned());
    expected.application_receiver = GroupCode::Given("APPR".to_owned());
    let mut chosen = Delimiters::new(b'|', b':', b'~');
    chosen.repetition = Some(b'!');
    chosen.release = Some(b'?');
    expected.delimiters = chosen;
    expected.line_break = true;
    assert_eq!(
        settings,
        Some(Settings {
            envelope: expected,
            spec: SpecOption::Builtin(BuiltinOption::of(None, Some("4010"), Some("X091A1"))),
        })
    );
}

#[test]
fn typed_date_and_time_and_a_bare_line_break() {
    let all = vec![
        ("sender_id".to_owned(), varchar("SENDER")),
        ("receiver_id".to_owned(), varchar("RECEIVER")),
        (
            "date".to_owned(),
            value(Kind::Date(19_724), "DATE 2024-01-02"),
        ),
        (
            "time".to_owned(),
            value(
                Kind::Time {
                    value: 37_815_000_000,
                    unit: TimeUnit::Microsecond,
                },
                "TIME 10:30:15",
            ),
        ),
        ("line_break".to_owned(), value(Kind::Null, "NULL")),
    ];
    let envelope = Settings::parse(&all).map(|settings| settings.envelope).ok();
    assert_eq!(
        envelope.as_ref().map(|e| (e.date, e.time)),
        Some((19_724, 37_815))
    );
    assert_eq!(envelope.map(|e| e.line_break), Some(true));
}

#[test]
fn an_unknown_option_lists_the_options() {
    assert!(
        error(vec![("header", value(Kind::Bool(true), "BOOLEAN true"))])
            .starts_with("x12: unknown option \"header\"; the options are \"sender_id\"")
    );
}

#[test]
fn compression_does_not_apply() {
    assert_eq!(
        error(vec![("compression", varchar("gzip"))]),
        "x12: the option \"compression\" does not apply: the format writes one uncompressed \
         file; compress it afterwards"
    );
}

#[test]
fn a_required_option_must_be_given() {
    let all = vec![("sender_id".to_owned(), varchar("SENDER"))];
    assert_eq!(
        Settings::parse(&all).map_err(|error| error.to_string()),
        Err(
            "x12: the option \"receiver_id\" is required; every one of \"sender_id\", \
             \"receiver_id\", \"date\", \"time\" must be given"
                .to_owned()
        )
    );
}

#[test]
fn a_bare_text_option_needs_a_value() {
    assert_eq!(
        error(vec![("usage_indicator", value(Kind::Null, "NULL"))]),
        "x12: the option \"usage_indicator\" needs a value"
    );
}

#[test]
fn wrong_types_name_the_option_value_and_form() {
    assert_eq!(
        error(vec![(
            "sender_qualifier",
            value(Kind::Integer(1), "INTEGER 1")
        )]),
        "x12: the option \"sender_qualifier\" is INTEGER 1; it must be text (VARCHAR)"
    );
    assert_eq!(
        error(vec![(
            "control_number",
            value(Kind::Integer(-1), "INTEGER -1")
        )]),
        "x12: the option \"control_number\" is INTEGER -1; it must be a whole number from 0 \
         to 18446744073709551615"
    );
    assert_eq!(
        error(vec![("line_break", varchar("yes"))]),
        "x12: the option \"line_break\" is VARCHAR \"yes\"; it must be a BOOLEAN"
    );
    assert_eq!(
        error(vec![(
            "version",
            value(Kind::Integer(5010), "INTEGER 5010")
        )]),
        "x12: the option \"version\" is INTEGER 5010; it must be text (VARCHAR) naming a \
         version"
    );
    assert_eq!(
        error(vec![("guide", value(Kind::Integer(222), "INTEGER 222"))]),
        "x12: the option \"guide\" is INTEGER 222; it must be text (VARCHAR) naming a guide"
    );
    assert_eq!(
        error(vec![("guide", value(Kind::Null, "NULL"))]),
        "x12: the option \"guide\" needs a value"
    );
    assert_eq!(
        error(vec![("delimiters", varchar("|"))]),
        "x12: the option \"delimiters\" is VARCHAR \"|\"; it must be a STRUCT of one-byte \
         texts with any of the fields element, component, segment, repetition and release, such \
         as {'element': '|'}"
    );
}

#[test]
fn a_date_is_a_date_or_iso_text() {
    let mut all = given(Vec::new());
    if let Some(slot) = all.get_mut(2) {
        slot.1 = varchar("2024-02-30");
    }
    assert_eq!(
        Settings::parse(&all).map_err(|error| error.to_string()),
        Err(
            "x12: the option \"date\" is VARCHAR \"2024-02-30\": date 2024-02-30 is not a \
             calendar date"
                .to_owned()
        )
    );
}

#[test]
fn a_time_is_whole_seconds() {
    let mut all = given(Vec::new());
    if let Some(slot) = all.get_mut(3) {
        slot.1 = value(
            Kind::Time {
                value: 37_800_500_000,
                unit: TimeUnit::Microsecond,
            },
            "TIME 10:30:00.5",
        );
    }
    assert_eq!(
        Settings::parse(&all).map_err(|error| error.to_string()),
        Err(
            "x12: the option \"time\" is TIME 10:30:00.5: time 10:30:00.5 has a fraction of \
             a second; the envelope holds whole seconds"
                .to_owned()
        )
    );
    if let Some(slot) = all.get_mut(3) {
        slot.1 = value(
            Kind::Time {
                value: 86_400_000_000,
                unit: TimeUnit::Microsecond,
            },
            "TIME 24:00:00",
        );
    }
    assert_eq!(
        Settings::parse(&all).map_err(|error| error.to_string()),
        Err(
            "x12: the option \"time\" is TIME 24:00:00: time 24:00:00 is out of range; it \
             must be from 00:00:00 to 23:59:59"
                .to_owned()
        )
    );
    if let Some(slot) = all.get_mut(3) {
        slot.1 = varchar("25:00");
    }
    assert_eq!(
        Settings::parse(&all).map_err(|error| error.to_string()),
        Err(
            "x12: the option \"time\" is VARCHAR \"25:00\": time 25:00:00 is out of range; \
             it must be from 00:00:00 to 23:59:59"
                .to_owned()
        )
    );
}

#[test]
fn a_time_ns_is_whole_seconds_too() {
    let ns = |value_ns: i64, shown: &str| {
        value(
            Kind::Time {
                value: value_ns,
                unit: TimeUnit::Nanosecond,
            },
            shown,
        )
    };
    let mut all = given(Vec::new());
    if let Some(slot) = all.get_mut(3) {
        slot.1 = ns(37_815_000_000_000, "TIME_NS 10:30:15");
    }
    let envelope = Settings::parse(&all).map(|settings| settings.envelope).ok();
    assert_eq!(envelope.map(|envelope| envelope.time), Some(37_815));
    if let Some(slot) = all.get_mut(3) {
        slot.1 = ns(37_800_500_000_000, "TIME_NS 10:30:00.5");
    }
    assert_eq!(
        Settings::parse(&all).map_err(|error| error.to_string()),
        Err(
            "x12: the option \"time\" is TIME_NS 10:30:00.5: time 10:30:00.5 has a fraction \
             of a second; the envelope holds whole seconds"
                .to_owned()
        )
    );
    if let Some(slot) = all.get_mut(3) {
        slot.1 = ns(86_400_000_000_000, "TIME_NS 24:00:00");
    }
    assert_eq!(
        Settings::parse(&all).map_err(|error| error.to_string()),
        Err(
            "x12: the option \"time\" is TIME_NS 24:00:00: time 24:00:00 is out of range; \
             it must be from 00:00:00 to 23:59:59"
                .to_owned()
        )
    );
}

fn delimiters(field: &str, given: OptionValue) -> OptionValue {
    value(
        Kind::Struct(vec![(field.to_owned(), given)]),
        "STRUCT {...}",
    )
}

#[test]
fn delimiters_are_one_byte_each() {
    assert_eq!(
        error(vec![("delimiters", delimiters("element", varchar("**")))]),
        "x12: delimiter element must be exactly one byte, got 2 bytes: \"**\""
    );
    assert_eq!(
        error(vec![("delimiters", delimiters("sub", varchar("|")))]),
        "x12: delimiters has no field \"sub\"; its fields are \"element\", \"component\", \
         \"segment\", \"repetition\", \"release\""
    );
    assert_eq!(
        error(vec![(
            "delimiters",
            delimiters("segment", value(Kind::Integer(7), "INTEGER 7"))
        )]),
        "x12: the option \"delimiters\" is INTEGER 7 in the field \"segment\"; it must be a \
         one-byte VARCHAR or BLOB"
    );
}

fn parsed_delimiters(field: &str, field_value: OptionValue) -> Option<Delimiters> {
    Settings::parse(&given(vec![("delimiters", delimiters(field, field_value))]))
        .map(|settings| settings.envelope.delimiters)
        .ok()
}

#[test]
fn a_field_left_out_keeps_the_envelopes_default() {
    assert_eq!(
        parsed_delimiters("element", varchar("|")),
        Some(Delimiters {
            element: b'|',
            ..Envelope::DEFAULT_DELIMITERS
        })
    );
    assert_eq!(
        parsed_delimiters("element", varchar("|")).map(|found| found.repetition),
        Some(Some(b'^'))
    );
}

#[test]
fn the_struct_alone_is_what_read_x12_reads_with() {
    assert_eq!(
        struct_delimiters(&delimiters("release", varchar("?"))),
        Ok(Delimiters {
            release: Some(b'?'),
            ..Envelope::DEFAULT_DELIMITERS
        })
    );
    assert_eq!(
        struct_delimiters(&varchar("?")),
        Err(DelimitersError::NotStruct {
            value: "VARCHAR \"?\"".to_owned()
        })
    );
}

#[test]
fn a_null_repetition_writes_none() {
    assert_eq!(
        parsed_delimiters("repetition", value(Kind::Null, "NULL")),
        Some(Delimiters {
            repetition: None,
            ..Envelope::DEFAULT_DELIMITERS
        })
    );
}

#[test]
fn dates_parse_strictly() {
    assert_eq!(parse_date("1970-01-01"), Some((1970, 1, 1)));
    assert_eq!(parse_date("2024-02-29"), Some((2024, 2, 29)));
    // The fields are text forms only: the envelope checks the calendar.
    assert_eq!(parse_date("2023-02-29"), Some((2023, 2, 29)));
    assert_eq!(parse_date("2024-1-02"), None);
    assert_eq!(parse_date("20240102"), None);
}

#[test]
fn times_parse_in_three_forms() {
    assert_eq!(parse_time("10:30"), Some((10, 30, 0)));
    assert_eq!(parse_time("1030"), Some((10, 30, 0)));
    assert_eq!(parse_time("10:30:15"), Some((10, 30, 15)));
    assert_eq!(parse_time("24:00"), Some((24, 0, 0)));
    assert_eq!(parse_time("10-30"), None);
    assert_eq!(parse_time("1:30"), None);
}

#[test]
fn unknown_options_are_reported_before_missing_ones() {
    let all = vec![("bogus".to_owned(), varchar("x"))];
    assert!(matches!(
        Settings::parse(&all),
        Err(CopyError::UnknownOption { .. })
    ));
}

fn list(items: Vec<OptionValue>) -> OptionValue {
    value(Kind::List(items), "VARCHAR[] [...]")
}

#[test]
fn packages_is_a_list_of_paths() {
    let settings = Settings::parse(&given(vec![(
        "packages",
        list(vec![varchar("a.json"), varchar("b.json")]),
    )]))
    .map(|settings| settings.spec);
    assert_eq!(
        settings.map_err(|error| error.to_string()),
        Ok(SpecOption::Packages(vec![
            "a.json".to_owned(),
            "b.json".to_owned()
        ]))
    );
}

#[test]
fn packages_and_version_are_refused_together() {
    let both = error(vec![
        ("packages", list(vec![varchar("a.json")])),
        ("version", varchar("4010")),
    ]);
    assert!(
        both.starts_with("x12: packages and version both name the spec (version \"4010\")"),
        "{both}"
    );
}

#[test]
fn packages_names_a_null_path_and_a_wrong_type() {
    assert_eq!(
        error(vec![(
            "packages",
            list(vec![varchar("a.json"), value(Kind::Null, "NULL")])
        )]),
        "x12: every path of packages must be a string; path 2 is NULL"
    );
    assert_eq!(
        error(vec![("packages", varchar("a.json"))]),
        "x12: packages must be a list of VARCHAR; found VARCHAR \"a.json\""
    );
    assert_eq!(
        error(vec![(
            "packages",
            list(vec![value(Kind::Integer(1), "INTEGER 1")])
        )]),
        "x12: packages must be a list of VARCHAR; found INTEGER 1"
    );
}

#[test]
fn packages_must_hold_a_path_and_a_value() {
    assert_eq!(
        error(vec![("packages", list(Vec::new()))]),
        "x12: packages must not be empty; give the package files, bases first and the top last"
    );
    assert_eq!(
        error(vec![("packages", value(Kind::Null, "NULL"))]),
        "x12: the option \"packages\" needs a value"
    );
}

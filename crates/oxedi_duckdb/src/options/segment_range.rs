//! The `segment_range` parameter: the segments whose rows a read builds.

use oxedi_core::api::SegmentChoice;

use crate::copy::{Kind, OptionValue};

/// The names of the two fields, in the order the messages give them.
const FIELDS: [&str; 2] = ["first", "count"];

/// The range `value` names: a STRUCT of exactly the fields `first` (the
/// 0-based index of the first segment) and `count` (how many segments), in
/// any order, each an integer from 0 to `u32::MAX`, which is past the last
/// segment a file can hold. `None` for any other value.
pub(super) fn of(value: &OptionValue) -> Option<SegmentChoice> {
    let Kind::Struct(fields) = &value.kind else {
        return None;
    };
    let number = |name: &str| {
        let (_, field) = fields.iter().find(|(field, _)| field == name)?;
        let Kind::Integer(number) = field.kind else {
            return None;
        };
        usize::try_from(u32::try_from(number).ok()?).ok()
    };
    let [first, count] = FIELDS.map(number);
    // Two fields found among exactly two: the STRUCT holds no other.
    (fields.len() == FIELDS.len()).then_some(())?;
    Some(SegmentChoice::Range {
        first: first?,
        count: count?,
    })
}

//! The blocks of a spec: the segment forms one idea takes and the codes it
//! reads, as the spec writes them.

use std::collections::BTreeMap;

use super::declare::spec_object;
use super::present;
use crate::spec_load::ElementPosition;

spec_object! {
    /// A block: the segments that carry one idea, the position of each
    /// concept in each segment, and the codes the block reads.
    BlockModel, "a block object with \"forms\"";
    /// The positions of each concept, by segment id and concept name.
    forms: BTreeMap<String, BTreeMap<String, ElementPosition>>, required;
    /// The segment that carries the block's extra ids, when it has one.
    #[serde(default, deserialize_with = "present")]
    ids: Option<BlockIdsModel>, optional;
    /// The entity codes the block names, by code.
    roles: BTreeMap<String, CodeNameModel>, default;
    /// The id qualifiers the block names, by qualifier.
    id_kinds: BTreeMap<String, CodeNameModel>, default;
}

spec_object! {
    /// The segment that holds a block's extra ids and where it holds the
    /// qualifier and the value of each.
    BlockIdsModel, "an ids object with \"segment\", \"qualifier\" and \"value\"";
    /// The segment id.
    segment: String, required;
    /// The position of the id qualifier.
    qualifier: ElementPosition, required;
    /// The position of the id value.
    value: ElementPosition, required;
}

spec_object! {
    /// The name of a code and whether it names the patient.
    CodeNameModel, "a code object with \"name\"";
    /// The name the code takes.
    name: String, required;
    /// Whether the code names the patient.
    patient: bool, default;
}

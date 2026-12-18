//! A compiled block: the segments that carry one idea, where each concept
//! sits in each, and the codes the block reads; and the rule that decides
//! what a mask hides of a party by those codes.

use std::collections::BTreeMap;

/// A block as the spec compiled it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockDef {
    /// The block's name, the key it has under `blocks`.
    pub name: String,
    /// The segments the block takes, sorted by segment id.
    pub forms: Vec<BlockForm>,
    /// The segment that holds the block's extra ids, when it has one.
    pub ids: Option<BlockIds>,
    /// The entity codes the block names, by code.
    pub roles: BTreeMap<String, CodeName>,
    /// The id qualifiers the block names, by qualifier.
    pub id_kinds: BTreeMap<String, CodeName>,
}

/// One segment a block takes and where it holds each concept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockForm {
    /// The segment id.
    pub segment: Vec<u8>,
    /// The concepts the segment holds, sorted by name.
    pub concepts: Vec<BlockConcept>,
}

/// A concept and where a segment holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockConcept {
    /// The concept's name.
    pub name: String,
    /// Where the segment holds it.
    pub place: BlockPlace,
}

/// The segment that holds a block's extra ids and where it holds the
/// qualifier and the value of each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockIds {
    /// The segment id.
    pub segment: Vec<u8>,
    /// Where the segment holds the id qualifier.
    pub qualifier: BlockPlace,
    /// Where the segment holds the id value.
    pub value: BlockPlace,
}

/// An element of a segment, or one of its components.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockPlace {
    /// 1-based element position.
    pub element: usize,
    /// 1-based component position inside the element, when the place names
    /// one.
    pub component: Option<usize>,
}

/// The name of a code and whether it names the patient.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeName {
    /// The name the code takes.
    pub name: String,
    /// Whether the code names the patient.
    pub patient: bool,
}

/// Which of a party's values a mask hides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hidden {
    /// The name and the first name.
    pub name: bool,
    /// The id.
    pub id: bool,
}

/// The name `names` gives each of `codes`; one unnamed code when `codes` is
/// absent or empty.
fn named<'b>(
    codes: Option<&[String]>,
    names: &'b BTreeMap<String, CodeName>,
) -> Vec<Option<&'b CodeName>> {
    match codes {
        Some(codes) if !codes.is_empty() => codes.iter().map(|code| names.get(code)).collect(),
        _ => vec![None],
    }
}

/// What a mask hides of a party whose entity code the block names `role`
/// and whose id qualifier it names `kind`: only a code the block names as
/// not the patient's is kept, so an unnamed one hides, and a hidden name
/// hides the id too, as a patient's id is patient data whatever its kind.
pub fn hidden(role: Option<&CodeName>, kind: Option<&CodeName>) -> Hidden {
    let kept = |code: Option<&CodeName>| code.is_some_and(|code| !code.patient);
    let name = !kept(role);
    Hidden {
        name,
        id: name || !kept(kind),
    }
}

impl BlockDef {
    /// The form the block takes in `segment`; `None` when it takes none.
    pub fn form(&self, segment: &[u8]) -> Option<&BlockForm> {
        let at = (self.forms).binary_search_by(|form| form.segment.as_slice().cmp(segment));
        at.ok().map(|index| &self.forms[index])
    }

    /// Whether a mask hides the name of every party whose entity code is one
    /// of `roles`: [`hidden`] of each code, folded, so one code the block
    /// does not name as other than the patient's hides it. A set that is
    /// absent (not fixed) or empty counts as one unnamed code, so it hides.
    pub fn name_hidden_over(&self, roles: Option<&[String]>) -> bool {
        let roles = named(roles, &self.roles);
        roles.iter().any(|&role| hidden(role, None).name)
    }
}

impl BlockForm {
    /// Where the segment holds `concept`; `None` when it holds none.
    pub fn place(&self, concept: &str) -> Option<BlockPlace> {
        let at = (self.concepts).binary_search_by(|held| held.name.as_str().cmp(concept));
        at.ok().map(|index| self.concepts[index].place)
    }
}

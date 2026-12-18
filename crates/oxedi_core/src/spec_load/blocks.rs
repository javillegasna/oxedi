//! A block: the segment forms one idea takes, checked against the segments
//! the spec defines.

use std::collections::BTreeMap;

use super::model::{BlockIdsModel, BlockModel, CodeNameModel};
use super::vocabulary::ElementPosition;
use crate::message::ElementRef;
use crate::spec::{
    BlockConcept, BlockDef, BlockForm, BlockIds, BlockPlace, CodeName, SegmentDef, element_def,
};

/// Why a block was rejected. A `key` is the path inside the block that holds
/// the fault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockError {
    /// The block takes no segment.
    NoForms,
    /// The block, a concept, a role or an id kind has an empty name.
    EmptyName {
        /// The key that holds the empty name.
        key: String,
    },
    /// A form or the ids name a segment the spec does not define.
    UndefinedSegment {
        /// The key that names the segment.
        key: String,
        /// The segment id as written.
        segment: String,
    },
    /// A place names an element or a component its segment does not define.
    UndefinedElement {
        /// The key that holds the place.
        key: String,
        /// The place as written.
        place: Box<ElementRef>,
    },
    /// A place names a composite element whole.
    CompositeElement {
        /// The key that holds the place.
        key: String,
        /// The place as written.
        place: Box<ElementRef>,
    },
}

impl std::error::Error for BlockError {}

/// Compiles the block `name` against the `segments` the spec compiled; the
/// first fault, in the order of the block's keys, is the error.
pub(super) fn compile_block(
    name: &str,
    model: &BlockModel,
    segments: &BTreeMap<Vec<u8>, SegmentDef>,
) -> Result<BlockDef, BlockError> {
    named("name", name)?;
    if model.forms.is_empty() {
        return Err(BlockError::NoForms);
    }
    let forms = (model.forms.iter())
        .map(|(segment, concepts)| compile_form(segment, concepts, segments))
        .collect::<Result<_, _>>()?;
    let ids = (model.ids.as_ref())
        .map(|ids| compile_ids(ids, segments))
        .transpose()?;
    Ok(BlockDef {
        name: name.to_string(),
        forms,
        ids,
        roles: compile_codes("roles", &model.roles)?,
        id_kinds: compile_codes("id_kinds", &model.id_kinds)?,
    })
}

fn named(key: &str, value: &str) -> Result<(), BlockError> {
    if value.is_empty() {
        return Err(BlockError::EmptyName { key: key.into() });
    }
    Ok(())
}

/// Fails when the spec does not define segment `id`, named at `key`.
fn defined(
    key: &str,
    id: &str,
    segments: &BTreeMap<Vec<u8>, SegmentDef>,
) -> Result<(), BlockError> {
    if !segments.contains_key(id.as_bytes()) {
        let (key, segment) = (key.into(), id.into());
        return Err(BlockError::UndefinedSegment { key, segment });
    }
    Ok(())
}

fn compile_form(
    id: &str,
    concepts: &BTreeMap<String, ElementPosition>,
    segments: &BTreeMap<Vec<u8>, SegmentDef>,
) -> Result<BlockForm, BlockError> {
    let key = format!("forms.{id}");
    defined(&key, id, segments)?;
    let concepts = (concepts.iter())
        .map(|(name, &at)| {
            named(&key, name)?;
            let place = compile_place(&format!("{key}.{name}"), id, segments, at)?;
            Ok(BlockConcept {
                name: name.clone(),
                place,
            })
        })
        .collect::<Result<_, BlockError>>()?;
    Ok(BlockForm {
        segment: id.as_bytes().to_vec(),
        concepts,
    })
}

fn compile_ids(
    model: &BlockIdsModel,
    segments: &BTreeMap<Vec<u8>, SegmentDef>,
) -> Result<BlockIds, BlockError> {
    let id = model.segment.as_str();
    defined("ids.segment", id, segments)?;
    Ok(BlockIds {
        segment: id.as_bytes().to_vec(),
        qualifier: compile_place("ids.qualifier", id, segments, model.qualifier)?,
        value: compile_place("ids.value", id, segments, model.value)?,
    })
}

/// The place `at` names in segment `id`: never a composite element whole.
fn compile_place(
    key: &str,
    id: &str,
    segments: &BTreeMap<Vec<u8>, SegmentDef>,
    at: ElementPosition,
) -> Result<BlockPlace, BlockError> {
    let ElementPosition { element, component } = at;
    let place = Box::new(ElementRef::new(id.as_bytes().to_vec(), element, component));
    let key = key.to_string();
    match element_def(segments, id.as_bytes(), element, component) {
        None => Err(BlockError::UndefinedElement { key, place }),
        Some(def) if component.is_none() && !def.composite.is_empty() => {
            Err(BlockError::CompositeElement { key, place })
        }
        Some(_) => Ok(BlockPlace { element, component }),
    }
}

/// The names `model` gives to codes; `section` is the key that holds them.
fn compile_codes(
    section: &str,
    model: &BTreeMap<String, CodeNameModel>,
) -> Result<BTreeMap<String, CodeName>, BlockError> {
    (model.iter())
        .map(|(code, entry)| {
            named(&format!("{section}.{code}"), &entry.name)?;
            let name = CodeName {
                name: entry.name.clone(),
                patient: entry.patient,
            };
            Ok((code.clone(), name))
        })
        .collect()
}

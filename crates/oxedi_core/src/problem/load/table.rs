//! The text of a table definition that was rejected.

use std::fmt;

use super::table_chain::Declared;
use crate::message::ElementRef;
use crate::problem::text::render_names;
use crate::spec::ReservedTable;
use crate::spec_load::{LoopNameClash, PartyRoles, TableDefError};

impl fmt::Display for TableDefError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TableDefError::EmptyName { what } => write!(f, "the {what} is empty"),
            TableDefError::DuplicateLoop { loop_name } => {
                write!(
                    f,
                    "loop {loop_name:?} is listed more than once in \"loops\""
                )
            }
            TableDefError::NoLoops => {
                write!(
                    f,
                    "\"loops\" is empty; a table anchors in at least one loop"
                )
            }
            TableDefError::UnknownLoop { name } => write!(f, "loop {name:?} does not exist"),
            TableDefError::ReservedName { name } => {
                write!(f, "the name {name:?} is taken by an automatic column")
            }
            TableDefError::EdgesName { name } => write!(
                f,
                "the name {name:?} is taken by the automatic table that links each loop instance to its parent; choose another name"
            ),
            TableDefError::ReservedTableName { table } => write!(
                f,
                "the name {:?} is one a binding gives a meaning of its own (one of {}); rename the table",
                table.name(),
                render_names(&ReservedTable::ALL.map(ReservedTable::name))
            ),
            TableDefError::ReservedLoopName { loop_name, clash } => write!(
                f,
                "loop {loop_name:?} would name an automatic table and its reference column, and {}; rename the loop",
                loop_clash(*clash)
            ),
            TableDefError::RefTaken { name, table } => {
                write!(f, "\"ref\" {name:?} is already used by table {table:?}")
            }
            TableDefError::RepeatWithoutSegment => write!(
                f,
                "\"repeat\" requires \"segment\": only a segment's elements repeat"
            ),
            TableDefError::ZeroStep => write!(f, "\"repeat.step\" is 0"),
            TableDefError::ZeroPosition { key } => {
                write!(f, "{key:?} must be a 1-based position; found 0")
            }
            TableDefError::OffsetBeyondStep { offset, step } => write!(
                f,
                "\"group_element\" {offset} is outside a group of {step} elements (offsets start at 0)"
            ),
            TableDefError::NestedAnchors { outer, inner } => write!(
                f,
                "anchor loops {outer:?} and {inner:?} nest; a table without \"segment\" anchors in loops that do not"
            ),
            TableDefError::SharedAnchor { loop_name, other } => write!(
                f,
                "loop {loop_name:?} already anchors table {other:?}; a loop anchors at most one table without \"segment\""
            ),
            TableDefError::ParentOfSeveralNames { parent, loops } => write!(
                f,
                "table {parent:?} above it anchors loops of several names ({}), whose ordinals count apart, so its reference column cannot tell its rows apart; anchor {parent:?} on loops of one name",
                render_names(loops)
            ),
            TableDefError::UnrelatedLoop { loop_name, anchor } => write!(
                f,
                "loop {loop_name:?} is neither anchor loop {anchor:?}, a loop inside it nor a loop above it"
            ),
            TableDefError::UnknownOccurrence {
                loop_name,
                occurrence,
                known,
            } => write!(
                f,
                "loop {loop_name:?} has no occurrence {occurrence:?}; {}",
                Declared(known)
            ),
            TableDefError::OccurrenceAndSegment { key, written } => write!(
                f,
                "\"occurrence\" already names the segment and its qualifier; {key:?} ({written}) does not go with it"
            ),
            TableDefError::OccurrenceSegments {
                occurrence,
                segments,
            } => write!(
                f,
                "occurrence {occurrence:?} is segment {:?} in anchor loop {:?} but segment {:?} in anchor loop {:?}; name the loop to read with \"loop\"",
                segments.first_segment, segments.first_loop, segments.segment, segments.loop_name
            ),
            TableDefError::AfterAnchor {
                occurrence,
                positions,
            } => write!(
                f,
                "occurrence {occurrence:?} (position {}) of loop {:?} comes after anchor loop {:?} opens (position {}): its segments arrive after the rows are appended, so the column never fills",
                positions.pos, positions.loop_name, positions.anchor, positions.anchor_pos
            ),
            TableDefError::PickNeedsOccurrence { written } => write!(
                f,
                "\"pick\" ({written}) requires \"occurrence\": only a named occurrence has a known repeat"
            ),
            TableDefError::PickOnSingle {
                loop_name,
                occurrence,
                pick,
            } => write!(
                f,
                "occurrence {occurrence:?} of loop {loop_name:?} appears at most once, so \"pick\" ({pick}) has nothing to choose from"
            ),
            TableDefError::PickBeyondMax {
                nth,
                loop_name,
                occurrence,
                max,
            } => write!(
                f,
                "\"pick\" {nth} is past occurrence {occurrence:?} of loop {loop_name:?}, which repeats at most {max} times"
            ),
            TableDefError::SegmentNotHeld { segment, loop_name } => write!(
                f,
                "segment {segment:?} is neither the trigger nor a segment of loop {loop_name:?}, so it is never read there"
            ),
            TableDefError::AnchorSegmentOnly {
                key,
                anchor_segment,
                written,
            } => write!(
                f,
                "{key:?} ({written}) does not apply in a table anchored on segment {anchor_segment:?}: its columns read that segment"
            ),
            TableDefError::NeedsSegment => write!(
                f,
                "the column names no \"segment\" or \"occurrence\" to read"
            ),
            TableDefError::GroupWithoutRepeat => {
                write!(f, "\"group_element\" requires the table's \"repeat\"")
            }
            TableDefError::SourceCount { found } => write!(
                f,
                "a column takes exactly one of \"element\", \"group_element\" or \"segment_index\"; found {found}"
            ),
            TableDefError::ComponentOnIndex => {
                write!(f, "\"component\" does not apply to \"segment_index\"")
            }
            TableDefError::PhiNeedsText { kind, found } => {
                write!(
                    f,
                    "\"phi\": {kind:?} applies to a text column; this column is {found}"
                )
            }
            TableDefError::PhiNeedsDate { found } => {
                write!(
                    f,
                    "\"phi\": \"date\" applies to a date column; this column is {found}"
                )
            }
            TableDefError::PhiOnControlElement { segment, element } => {
                write!(
                    f,
                    "\"phi\" cannot flag {}: it is an envelope control number or count; diagnostics about envelope controls quote it unmasked, so it cannot be flagged; remove \"phi\" from this column",
                    ElementRef::simple(segment.as_bytes(), *element)
                )
            }
            TableDefError::ClearAgainstBlock { mask } => {
                write!(
                    f,
                    "\"phi\": \"clear\" shows what block {:?} masks as {:?}: occurrence {:?} of loop {:?} reads a party whose entity code {}, so the party may be a patient; remove \"phi\" to take the block's state, or write \"phi\": {:?}",
                    mask.block,
                    mask.kind.word(),
                    mask.occurrence,
                    mask.loop_name,
                    roles(&mask.roles),
                    mask.kind.word()
                )
            }
            TableDefError::UnknownPhiSeed { name } => {
                write!(
                    f,
                    "\"phi_seed\" names column {name:?}, which the table does not have; name an existing column flagged \"phi\": \"id\", or set \"phi_seed\": null"
                )
            }
            TableDefError::PhiSeedNotId { name } => {
                write!(
                    f,
                    "\"phi_seed\" names column {name:?}, which is not flagged \"phi\": \"id\"; flag it \"id\", name another \"id\" column, or set \"phi_seed\": null"
                )
            }
        }
    }
}

/// What fixes a refused party's entity code, as a clause after "whose
/// entity code": the codes, or why nothing fixes them.
fn roles(roles: &PartyRoles) -> String {
    match roles {
        PartyRoles::Fixed(codes) => format!("may be {}", render_names(codes)),
        PartyRoles::Free => "no qualifier, \"where\" or trigger fixes".to_string(),
        PartyRoles::NotFirst => {
            "only its loop's trigger fixes, and the column's \"pick\" takes a later segment"
                .to_string()
        }
        PartyRoles::OpensWithout { child, segment } => format!(
            "only its loop's trigger fixes, but child loop {child:?} can open the loop without it and the loop holds {segment:?} again"
        ),
    }
}

/// The clause that says what a loop's name is taken by.
fn loop_clash(clash: LoopNameClash) -> String {
    match clash {
        LoopNameClash::AutomaticColumn => {
            "that name is taken by the automatic columns row, loop and segment".to_string()
        }
        LoopNameClash::EdgesTable => {
            "that name is taken by the automatic table that links each loop instance to its parent"
                .to_string()
        }
        LoopNameClash::ReservedTable(_) => format!(
            "that name is one a binding gives a meaning of its own (one of {})",
            render_names(&ReservedTable::ALL.map(ReservedTable::name))
        ),
    }
}

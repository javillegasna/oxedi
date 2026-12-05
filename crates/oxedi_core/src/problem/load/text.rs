//! The parts of the load error's text that are built from lists.

use std::fmt;

use crate::problem::text::{TriggerConditions, render_names};
use crate::spec::Trigger;
use crate::spec_load::UnderProblem;

/// The parent of sibling loops as a message names it: quoted, or `the root`.
pub(super) struct Under<'a>(pub(super) Option<&'a str>);

impl fmt::Display for Under<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(parent) => write!(f, "{parent:?}"),
            None => write!(f, "the root"),
        }
    }
}

/// The loops of a parent cycle in walk order, back to the first, e.g.
/// `loops form a parent cycle: a -> b -> a`.
pub(super) fn write_cycle(f: &mut fmt::Formatter<'_>, members: &[String]) -> fmt::Result {
    let mut walk: Vec<&str> = members.iter().map(String::as_str).collect();
    walk.extend(members.first().map(String::as_str));
    write!(f, "loops form a parent cycle: {}", walk.join(" -> "))
}

/// Two sibling loops that share one trigger, with its conditions and code
/// lists when it has any.
pub(super) fn write_ambiguous(
    f: &mut fmt::Formatter<'_>,
    [first, second]: [&String; 2],
    parent: Option<&str>,
    trigger: &Trigger,
) -> fmt::Result {
    write!(
        f,
        "loops {first:?} and {second:?} under {} share the identical trigger {:?}",
        Under(parent),
        String::from_utf8_lossy(&trigger.segment)
    )?;
    write!(f, "{}", TriggerConditions(trigger))
}

/// A loop's `under` that its parents cannot take, and what to write instead.
pub(super) fn write_under(
    f: &mut fmt::Formatter<'_>,
    loop_name: &str,
    problem: &UnderProblem,
) -> fmt::Result {
    match problem {
        UnderProblem::NotAParent { key, parents } => write!(
            f,
            "loop {loop_name:?} sets \"under\" for {key:?}, which is not one of its parents {}: \
             key \"under\" by a parent the transaction set gives the loop",
            render_names(parents)
        ),
        UnderProblem::OneParent {
            parent: Some(parent),
        } => write!(
            f,
            "loop {loop_name:?} has \"under\", but it sits under one parent, {parent:?}: write \
             \"usage\" and \"max\" on the loop itself"
        ),
        UnderProblem::OneParent { parent: None } => write!(
            f,
            "loop {loop_name:?} has \"under\", but it is a top loop: write \"usage\" and \"max\" \
             on the loop itself"
        ),
        UnderProblem::ZeroMax { parent } => write!(
            f,
            "loop {loop_name:?} has \"max\" 0 under {parent:?}; a loop that may appear appears at \
             least once"
        ),
    }
}

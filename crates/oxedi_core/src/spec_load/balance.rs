//! Balancing rules: amounts that must add up inside one instance of a loop,
//! their compilation against the loops and the `segments` section, and the
//! text that describes them in messages. Their JSON shape is in `model/rules.rs`.
//!
//! A rule names the loop whose every instance it checks (`per`), a `target`
//! and a `sum`, each a list of signed values. A value reads one or more
//! elements (or one component of each) of every appearance of an occurrence,
//! in the `per` instance itself or in a loop below it; every appearance adds
//! to the side it belongs to. The rule holds when both sides are equal, to
//! the last decimal place.

use std::collections::BTreeMap;

use super::balance_error::BalanceError;
use super::error::SpecError;
use super::model::{BalanceModel, TermModel};
use crate::message::ElementRef;
use crate::spec::{BalanceRule, BalanceTerm, ElementDef, LoopId, Sign, Spec, element_def};
use crate::value::ElementType;

/// Compiles the `balancing` section against the loops and segments of `spec`.
pub(super) fn compile_balancing(
    spec: &Spec,
    rules: &BTreeMap<String, BalanceModel>,
) -> Result<Vec<BalanceRule>, SpecError> {
    rules
        .iter()
        .map(|(name, def)| {
            let bad = |reason| SpecError::BadBalance {
                rule: name.to_string(),
                reason: Box::new(reason),
            };
            if name.is_empty() {
                return Err(bad(BalanceError::EmptyName));
            }
            compile_rule(spec, name, def).map_err(bad)
        })
        .collect()
}

/// The elements a rule has counted so far, with where each was named.
type Counted = Vec<((LoopId, usize, usize, Option<usize>), String)>;

/// The terms of one rule while they compile: the elements counted so far,
/// each with the key it was named at, and the largest scale among them.
struct RuleTerms<'s> {
    spec: &'s Spec,
    per: LoopId,
    counted: Counted,
    scale: u8,
}

impl<'s> RuleTerms<'s> {
    fn new(spec: &'s Spec, per: LoopId) -> RuleTerms<'s> {
        RuleTerms {
            spec,
            per,
            counted: Counted::new(),
            scale: 0,
        }
    }

    /// Compiles one side of the rule, written at `key` (`target` or `sum`):
    /// it lists at least one value, and each compiles in the order written.
    fn side(
        &mut self,
        key: &'static str,
        terms: &[TermModel],
    ) -> Result<Vec<BalanceTerm>, BalanceError> {
        if terms.is_empty() {
            return Err(BalanceError::NoTerms { key });
        }
        terms
            .iter()
            .enumerate()
            .map(|(i, term)| self.compile_term(&format!("{key}[{i}]"), term))
            .collect()
    }

    fn compile_term(&mut self, at: &str, term: &TermModel) -> Result<BalanceTerm, BalanceError> {
        let spec = self.spec;
        let loop_id = term_loop(spec, self.per, at, term.loop_name.as_deref())?;
        let def = spec.get(loop_id);
        let (occurrence, segment) = def
            .occurrences
            .iter()
            .enumerate()
            .find(|(_, occurrence)| occurrence.name == term.occurrence)
            .map(|(index, occurrence)| (index, occurrence.segment.as_slice()))
            .ok_or_else(|| BalanceError::UnknownOccurrence {
                key: format!("{at}.occurrence"),
                loop_name: def.name.clone(),
                occurrence: term.occurrence.clone(),
            })?;
        let read = BalanceTerm {
            loop_id,
            occurrence,
            elements: term.elements.clone(),
            component: term.component,
            negative: term.sign == Sign::Minus,
        };
        self.read_elements(at, &read, segment)?;
        Ok(read)
    }

    /// Checks the elements `term` reads, written at `{at}.elements`, from its
    /// occurrence of `segment`: there is at least one, each is a decimal and
    /// none is read by the rule already. Records each as counted and raises
    /// the scale to the largest among them.
    fn read_elements(
        &mut self,
        at: &str,
        term: &BalanceTerm,
        segment: &[u8],
    ) -> Result<(), BalanceError> {
        if term.elements.is_empty() {
            return Err(BalanceError::NoElements {
                key: format!("{at}.elements"),
            });
        }
        for (j, &element) in term.elements.iter().enumerate() {
            let key = format!("{at}.elements[{j}]");
            let place = ElementRef::new(segment.to_vec(), element, term.component);
            let found = element_def(&self.spec.segments, segment, element, term.component);
            self.scale = self.scale.max(decimal_scale(found, &key, &place)?);
            let address = (term.loop_id, term.occurrence, element, term.component);
            if let Some((_, first)) = self.counted.iter().find(|(seen, _)| *seen == address) {
                return Err(BalanceError::RepeatedValue {
                    key,
                    first: first.clone(),
                    place,
                });
            }
            self.counted.push((address, key));
        }
        Ok(())
    }
}

fn compile_rule(spec: &Spec, name: &str, def: &BalanceModel) -> Result<BalanceRule, BalanceError> {
    let per = spec
        .loop_id(&def.per)
        .ok_or_else(|| BalanceError::UnknownLoop {
            key: "per".into(),
            name: def.per.clone(),
        })?;
    let mut terms = RuleTerms::new(spec, per);
    let target = terms.side("target", &def.target)?;
    let sum = terms.side("sum", &def.sum)?;
    Ok(BalanceRule {
        name: name.to_string(),
        per,
        target,
        sum,
        scale: terms.scale,
    })
}

/// The loop a term reads, written at `{at}.loop`: `per` when the term names
/// none, otherwise the named loop, as its first copy, which must have a copy
/// that is a copy of `per` or sits below one.
fn term_loop(
    spec: &Spec,
    per: LoopId,
    at: &str,
    name: Option<&str>,
) -> Result<LoopId, BalanceError> {
    let Some(name) = name else {
        return Ok(per);
    };
    let key = format!("{at}.loop");
    let id = spec
        .loop_id(name)
        .ok_or_else(|| BalanceError::UnknownLoop {
            key: key.clone(),
            name: name.to_string(),
        })?;
    let under_per = |copy: LoopId| {
        let above = spec.ancestors(copy);
        spec.copies(per)
            .any(|per| copy == per || above.contains(&per))
    };
    if !spec.copies(id).any(under_per) {
        return Err(BalanceError::LoopOutsidePer {
            key,
            loop_name: name.to_string(),
            per: spec.loop_name(per).to_string(),
        });
    }
    Ok(id)
}

/// The scale of an element a term reads, named `place` at `key`: the element
/// must be defined and be a simple `R` element or an `R` component.
fn decimal_scale(
    def: Option<&ElementDef>,
    key: &str,
    place: &ElementRef,
) -> Result<u8, BalanceError> {
    match def {
        None => Err(BalanceError::UndefinedElement {
            key: key.to_string(),
            place: place.clone(),
        }),
        Some(ElementDef {
            kind: ElementType::R { scale },
            composite,
            ..
        }) if composite.is_empty() => Ok(*scale),
        Some(def) => Err(BalanceError::NotDecimal {
            key: key.to_string(),
            place: place.clone(),
            found: def.kind.code(),
        }),
    }
}

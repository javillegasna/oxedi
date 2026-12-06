//! The text of a balancing rule that was rejected.

use std::fmt;

use crate::spec_load::BalanceError;

impl fmt::Display for BalanceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BalanceError::EmptyName => write!(f, "the rule name is empty"),
            BalanceError::UnknownLoop { key, name } => {
                write!(
                    f,
                    "{key} names loop {name:?}, which the spec does not declare"
                )
            }
            BalanceError::NoTerms { key } => {
                write!(f, "{key} is empty; list at least one value")
            }
            BalanceError::LoopOutsidePer {
                key,
                loop_name,
                per,
            } => write!(
                f,
                "{key} reads loop {loop_name:?}, which is neither the rule's \"per\" loop \
                 {per:?} nor a loop below it"
            ),
            BalanceError::UnknownOccurrence {
                key,
                loop_name,
                occurrence,
            } => write!(
                f,
                "{key} names occurrence {occurrence:?}, which loop {loop_name:?} does not declare"
            ),
            BalanceError::NoElements { key } => {
                write!(f, "{key} is empty; list at least one element position")
            }
            BalanceError::UndefinedElement { key, place } => write!(
                f,
                "{key} names {place}, which the \"segments\" section does not define"
            ),
            BalanceError::NotDecimal { key, place, found } => write!(
                f,
                "{key} names {place}, of type {found}; a balancing value must be of type R"
            ),
            BalanceError::RepeatedValue { key, first, place } => write!(
                f,
                "{key} counts {place} of the same occurrence that {first} already counts"
            ),
        }
    }
}

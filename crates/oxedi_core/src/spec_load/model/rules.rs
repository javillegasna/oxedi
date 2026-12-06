//! The version declaration and the balancing rules, as written.

use super::declare::spec_object;
use super::present;
use crate::spec::Sign;

spec_object! {
    /// The element of a segment that declares the version a file is written in,
    /// and the values the spec accepts there.
    VersionModel, "a version object";
    /// The segment that holds the declaration.
    segment: String, required;
    /// 1-based element position of the declaration.
    element: usize, required;
    /// The values the spec covers; when left out, the codes of element
    /// `element` of `segments.<segment>`, in the order written.
    #[serde(default, deserialize_with = "present")]
    values: Option<Vec<String>>, optional;
}

spec_object! {
    /// Amounts that must add up inside each instance of a loop.
    BalanceModel, "a balancing rule object";
    /// The loop whose instances are checked.
    per: String, required;
    /// The values the sum must equal, added together.
    target: Vec<TermModel>, required;
    /// The values added together.
    sum: Vec<TermModel>, required;
}

spec_object! {
    /// One value of a balancing rule: elements of an occurrence, added with a sign.
    TermModel, "a balancing value object";
    /// The loop that holds the occurrence, when not the rule's `per` loop.
    loop_name as "loop": Option<String>, optional;
    /// The occurrence.
    occurrence: String, required;
    /// 1-based component position inside each element, when the value is one.
    component: Option<usize>, optional;
    /// Whether the value is added or subtracted.
    sign: Sign, default_or_null;
    /// 1-based element positions whose values are added.
    elements: Vec<usize>, required;
}

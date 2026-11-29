//! Cases of the binding reader: what it finds in a small piece of source.

use super::binding_uses::{BindingKind, BindingUse, binding_uses};

fn at(kind: BindingKind, line: usize, path: &str) -> BindingUse {
    BindingUse {
        kind,
        line,
        path: path.to_owned(),
    }
}

fn root(name: &str, line: usize, path: &str) -> BindingUse {
    at(BindingKind::Root(name.to_owned()), line, path)
}

fn cases() -> Vec<(&'static str, &'static str, Vec<BindingUse>)> {
    vec![
        ("a_plain_api_use", "use oxedi_core::api::Spec;", vec![]),
        (
            "a_root_item",
            "use oxedi_core::Spec;",
            vec![root("Spec", 1, "oxedi_core::Spec")],
        ),
        (
            "a_group_over_lines",
            "use oxedi_core::{\n    api::Spec,\n    spec::LoopId,\n};",
            vec![root("spec", 3, "oxedi_core::spec::LoopId")],
        ),
        (
            "a_nested_group",
            "use oxedi_core::{api::{A, B}, value};",
            vec![root("value", 1, "oxedi_core::value")],
        ),
        (
            "a_leading_colon_path",
            "use ::oxedi_core::Spec;",
            vec![root("Spec", 1, "oxedi_core::Spec")],
        ),
        (
            "space_and_a_line_break_around_the_separator",
            "let x = oxedi_core :: X;\nlet y = oxedi_core::\n    Y;",
            vec![root("X", 1, "oxedi_core::X"), root("Y", 3, "oxedi_core::Y")],
        ),
        (
            "a_path_in_a_string",
            "let s = \"oxedi_core::Spec\";",
            vec![root("Spec", 1, "oxedi_core::Spec")],
        ),
        (
            "an_inline_path",
            "let x = oxedi_core::Builtin::all();",
            vec![root("Builtin", 1, "oxedi_core::Builtin::all")],
        ),
        (
            "an_inline_api_path",
            "let x = oxedi_core::api::Builtin::all();",
            vec![],
        ),
        (
            "the_api_renamed_as_a_module",
            "use oxedi_core::api as door;",
            vec![],
        ),
        (
            "the_crate_aliased",
            "use oxedi_core as core;",
            vec![at(BindingKind::Alias, 1, "use oxedi_core as core")],
        ),
        (
            "an_extern_crate_alias",
            "extern crate oxedi_core as x;",
            vec![at(BindingKind::Alias, 1, "extern crate oxedi_core as x")],
        ),
        (
            "a_glob",
            "use oxedi_core::*;",
            vec![at(BindingKind::Glob, 1, "oxedi_core::*")],
        ),
        (
            "self_in_a_group",
            "use oxedi_core::{self, api::X};",
            vec![at(BindingKind::SelfRoot, 1, "oxedi_core::self")],
        ),
        (
            "a_comment_and_strings",
            "// oxedi_core::Spec\nlet p = \"../oxedi_core/tests\";\ninclude_str!(\"../../oxedi_core/specs/x.json\");",
            vec![],
        ),
        (
            "the_tail_of_a_longer_name",
            "my_oxedi_core::X; a::oxedi_core::Y;",
            vec![],
        ),
    ]
}

#[test]
fn the_reader_finds_every_path_outside_the_door() {
    for (name, source, expected) in cases() {
        assert_eq!(binding_uses(source), expected, "{name}");
    }
}

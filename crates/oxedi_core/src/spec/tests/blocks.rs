//! The rule that decides what a mask hides of a party, over one code and
//! over the set of entity codes an occurrence admits.

use std::collections::BTreeMap;

use crate::spec::{BlockDef, CodeName, hidden};

/// A block that names a patient role `QC`, a provider role `85`, a patient id
/// kind `MI` and a provider id kind `XX`.
fn block() -> BlockDef {
    let names = |codes: [(&str, bool); 2]| -> BTreeMap<String, CodeName> {
        let name = |(code, patient): (&str, bool)| {
            let name = format!("{code}_name");
            (code.to_string(), CodeName { name, patient })
        };
        codes.into_iter().map(name).collect()
    };
    BlockDef {
        name: "party".to_string(),
        forms: Vec::new(),
        ids: None,
        roles: names([("QC", true), ("85", false)]),
        id_kinds: names([("MI", true), ("XX", false)]),
    }
}

fn codes(codes: &[&str]) -> Vec<String> {
    codes.iter().map(ToString::to_string).collect()
}

#[test]
fn the_rule_over_sets_is_the_rule_over_each_code() {
    let block = block();
    // (entity codes, whether a mask hides the name); `None` is not fixed.
    let cases: [(Option<&[&str]>, bool); 7] = [
        (Some(&["85"]), false),
        (Some(&["85", "QC"]), true),
        (Some(&["85", "ZZ"]), true),
        (Some(&["QC"]), true),
        (Some(&["ZZ"]), true),
        (None, true),
        (Some(&[]), true),
    ];
    for (roles, expected) in cases {
        let roles = roles.map(codes);
        let over = block.name_hidden_over(roles.as_deref());
        assert_eq!(over, expected, "{roles:?}");
        let each = roles.iter().flatten();
        let folded = each.map(|role| hidden(block.roles.get(role), None).name);
        if let Some(folded) = folded.reduce(|a, b| a || b) {
            assert_eq!(over, folded, "{roles:?}: the fold of each code");
        }
    }
}

//! Holds the bindings to the api door: every path a binding writes to the core goes through
//! `oxedi_core::api`, the crate is never aliased or renamed, and the manifest names it as it is.

use super::binding_uses::{BindingKind, BindingUse, binding_uses};
use super::files::collect_rs;
use super::table::{BINDINGS, Binding};
use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::path::Path;

#[derive(Debug, PartialEq, Eq)]
pub enum BindingViolation {
    /// A path that does not go through `oxedi_core::api`.
    OutsideDoor {
        binding: String,
        file: String,
        found: BindingUse,
    },
    /// The core crate under another name.
    Alias {
        binding: String,
        file: String,
        found: BindingUse,
    },
    /// The manifest depends on the core under another name.
    Renamed {
        binding: String,
        manifest: String,
        line: String,
    },
    /// The manifest takes the core from a renamed entry of the root manifest's
    /// `[workspace.dependencies]`.
    WorkspaceRenamed { binding: String, line: String },
    /// A pending root item the binding no longer names.
    Stale { binding: String, item: String },
}

impl fmt::Display for BindingViolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutsideDoor {
                binding,
                file,
                found,
            } => write!(
                f,
                "{binding} reaches the core outside the api door · {file}:{} · {} · import it from oxedi_core::api, or add it to the door when a binding needs it",
                found.line, found.path
            ),
            Self::Alias {
                binding,
                file,
                found,
            } => write!(
                f,
                "{binding} aliases the core crate · {file}:{} · {} · name oxedi_core::api in each path",
                found.line, found.path
            ),
            Self::Renamed {
                binding,
                manifest,
                line,
            } => write!(
                f,
                "{binding} renames the core crate in its manifest · {manifest} · {line} · depend on oxedi_core by its name"
            ),
            Self::WorkspaceRenamed { binding, line } => write!(
                f,
                "{binding} takes the core crate from a renamed entry of [workspace.dependencies] in the root Cargo.toml · {line} · name the entry oxedi_core, without package"
            ),
            Self::Stale { binding, item } => write!(
                f,
                "{binding} no longer names oxedi_core::{item} outside the api door · pending list of {binding} in crates/oxedi_core/tests/architecture/table.rs · remove \"{item}\" from it"
            ),
        }
    }
}

/// The pending items of `binding` that no file names: `used` holds every root name its files write.
pub fn stale_pending(binding: &Binding, used: &BTreeSet<String>) -> Vec<BindingViolation> {
    let unused = binding.pending.iter().filter(|p| !used.contains(**p));
    let stale = |item: &&str| BindingViolation::Stale {
        binding: binding.name.to_owned(),
        item: (*item).to_owned(),
    };
    unused.map(stale).collect()
}

/// The violations in one binding's source file, and every use it holds (the pending ones
/// included). `file` is the path as it is reported.
pub fn file_violations(
    binding: &Binding,
    file: &str,
    text: &str,
) -> (Vec<BindingViolation>, Vec<BindingUse>) {
    let pending = |k: &BindingKind| matches!(k, BindingKind::Root(n) if binding.pending.contains(&n.as_str()));
    let uses = binding_uses(text);
    let violation = |found: &BindingUse| {
        let (binding, file, found) = (binding.name.to_owned(), file.to_owned(), found.clone());
        match found.kind {
            BindingKind::Alias => BindingViolation::Alias {
                binding,
                file,
                found,
            },
            _ => BindingViolation::OutsideDoor {
                binding,
                file,
                found,
            },
        }
    };
    let found = uses.iter().filter(|u| !pending(&u.kind)).map(violation);
    (found.collect(), uses)
}

/// `true` when a manifest line renames the core package, written with either kind of quotes.
fn renames_core(line: &str) -> bool {
    line.contains("package") && (line.contains("\"oxedi_core\"") || line.contains("'oxedi_core'"))
}

/// The violation in a manifest: a dependency on the core that renames the package, written
/// with either kind of quotes, in the binding's own manifest, or in the workspace's
/// `[workspace.dependencies]` under a name the binding takes with `<name>.workspace = true`.
/// `workspace` is the text of the root manifest.
pub fn manifest_violation(
    binding: &Binding,
    text: &str,
    workspace: &str,
) -> Option<BindingViolation> {
    let own = text.lines().find(|l| renames_core(l));
    if let Some(line) = own {
        return Some(BindingViolation::Renamed {
            binding: binding.name.to_owned(),
            manifest: format!("{}/Cargo.toml", binding.path()),
            line: line.trim().to_owned(),
        });
    }
    // Spaces do not matter in `foo.workspace = true` or `foo = { workspace = true }`.
    let compact: Vec<String> = text
        .lines()
        .map(|l| l.split_whitespace().collect())
        .collect();
    let uses = |name: &str| {
        let (dotted, table) = (format!("{name}.workspace"), format!("{name}={{workspace"));
        compact
            .iter()
            .any(|l| l.starts_with(&dotted) || l.starts_with(&table))
    };
    let renamed = |l: &&str| {
        let name = l.split('=').next().unwrap_or("").trim();
        renames_core(l) && !name.is_empty() && uses(name)
    };
    let line = workspace.lines().find(renamed)?;
    Some(BindingViolation::WorkspaceRenamed {
        binding: binding.name.to_owned(),
        line: line.trim().to_owned(),
    })
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| {
        panic!(
            "cannot read {}: {e} · it must be UTF-8 and readable",
            path.display()
        )
    })
}

/// Every violation of every binding: its manifest and each `.rs` file under its `src`, tests
/// included.
pub fn binding_violations() -> Vec<BindingViolation> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let workspace = read(&root.join("../../Cargo.toml"));
    let mut found = Vec::new();
    for binding in BINDINGS {
        let dir = root.join(binding.dir);
        found.extend(manifest_violation(
            binding,
            &read(&dir.join("Cargo.toml")),
            &workspace,
        ));
        let src = dir.join("src");
        let mut files = Vec::new();
        collect_rs(&src, &src, &mut files);
        files.sort();
        let mut used = BTreeSet::new();
        for rel in files {
            let rel_text = rel.to_string_lossy().replace('\\', "/");
            let shown = format!("{}/src/{rel_text}", binding.path());
            let (violations, uses) = file_violations(binding, &shown, &read(&src.join(&rel)));
            found.extend(violations);
            used.extend(uses.into_iter().filter_map(|u| match u.kind {
                BindingKind::Root(name) => Some(name),
                _ => None,
            }));
        }
        found.extend(stale_pending(binding, &used));
    }
    found
}

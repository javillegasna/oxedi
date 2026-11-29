//! Reads how a binding's source names the core crate: every `oxedi_core::` path, and the aliases
//! of the crate. Like the reader of `scan.rs` it works on text, with comments blanked and string
//! literals kept, so a path written inside a string counts as a use too.

use super::blank::{blank_comments_and_escapes, is_ident};
use super::scan::{group_item_starts, line_starts, path_text, text_at};

/// How a path names the core.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BindingKind {
    /// An item or module of the core's root other than `api`, by its first segment.
    Root(String),
    /// `oxedi_core::*`.
    Glob,
    /// `self` in a group right after `oxedi_core::`, which names the crate root.
    SelfRoot,
    /// `use oxedi_core as x` or `extern crate oxedi_core as x`.
    Alias,
}

/// One path of a binding's file that does not go through `oxedi_core::api`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BindingUse {
    pub kind: BindingKind,
    /// 1-based line of the path.
    pub line: usize,
    /// The path as written, from `oxedi_core` to its end; for an alias, `use oxedi_core as x` or
    /// `extern crate oxedi_core as x`.
    pub path: String,
}

const CORE: &[u8] = b"oxedi_core";

/// The uses in one file that do not go through the api door.
pub fn binding_uses(text: &str) -> Vec<BindingUse> {
    let clean = blank_comments_and_escapes(text);
    let reader = Reader {
        lines: line_starts(&clean),
        clean,
    };
    let mut found = Vec::new();
    (0..reader.clean.len())
        .filter(|&at| reader.names_core(at))
        .for_each(|at| reader.after_name(at, at + CORE.len(), &mut found));
    found
}

struct Reader {
    clean: Vec<u8>,
    lines: Vec<usize>,
}

impl Reader {
    /// `oxedi_core` as a whole name that starts a path: not the tail of a longer name or path.
    fn names_core(&self, at: usize) -> bool {
        let before = at.checked_sub(1).map(|i| self.clean[i]);
        let after = self.clean.get(at + CORE.len());
        self.clean[at..].starts_with(CORE)
            && !before.is_some_and(is_ident)
            && !self.follows_path(at)
            && !after.is_some_and(|&c| is_ident(c))
    }

    /// Whether `::` right before `at` continues a path (`a::oxedi_core`); a leading `::` does not.
    fn follows_path(&self, at: usize) -> bool {
        let head = &self.clean[..at];
        head.ends_with(b"::") && head[..at - 2].last().is_some_and(|&c| is_ident(c))
    }

    /// The offset of the first byte from `at` that is not whitespace.
    fn skip_space(&self, at: usize) -> usize {
        at + self.clean[at..]
            .iter()
            .take_while(|c| c.is_ascii_whitespace())
            .count()
    }

    /// Reads what follows the crate name: a path, a group of paths or an `as` alias.
    fn after_name(&self, at: usize, end: usize, found: &mut Vec<BindingUse>) {
        let sep = self.skip_space(end);
        if self.clean[sep..].starts_with(b"::") {
            let tail = self.skip_space(sep + 2);
            if self.clean.get(tail) == Some(&b'{') {
                let (starts, _) = group_item_starts(&self.clean, tail);
                starts.iter().for_each(|&s| self.item(s, found));
            } else {
                self.item(tail, found);
            }
            return;
        }
        let alias = &self.clean[sep..];
        let keyword = alias.starts_with(b"as") && !alias.get(2).is_some_and(|&c| is_ident(c));
        if keyword {
            let name_at = self.skip_space(sep + 2);
            let name = text_at(&self.clean, name_at, is_ident);
            let head = self.clean[..at].trim_ascii_end();
            let lead = if head.ends_with(b"extern crate") {
                "extern crate"
            } else {
                "use"
            };
            let path = format!("{lead} oxedi_core as {name}");
            self.push(end, BindingKind::Alias, path, found);
        }
    }

    /// One path that starts at `start`, right after `oxedi_core::` or at an item of its group.
    fn item(&self, start: usize, found: &mut Vec<BindingUse>) {
        let name = text_at(&self.clean, start, is_ident);
        let (kind, path) = match name.as_str() {
            "api" => return,
            "self" => (BindingKind::SelfRoot, "oxedi_core::self".to_owned()),
            "" if self.clean.get(start) == Some(&b'*') => {
                (BindingKind::Glob, "oxedi_core::*".to_owned())
            }
            "" => return,
            _ => (
                BindingKind::Root(name),
                format!("oxedi_core::{}", path_text(&self.clean, start)),
            ),
        };
        self.push(start, kind, path, found);
    }

    fn push(&self, at: usize, kind: BindingKind, path: String, found: &mut Vec<BindingUse>) {
        let line = self.lines.partition_point(|&s| s <= at);
        found.push(BindingUse { kind, line, path });
    }
}

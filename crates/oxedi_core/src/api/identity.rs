//! The built-in a transaction set, a version and a guide name.

use crate::spec_load::{Builtin, UnknownBuiltin, Version};

/// A transaction set, a version and a guide, which together name a built-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Identity<'t> {
    /// The transaction set, as the registry writes it.
    pub transaction: &'t str,
    /// The version of that set.
    pub version: Version,
    /// The guide of that version, as the built-in's package id ends.
    pub guide: &'t str,
}

impl Identity<'static> {
    /// The built-in a read uses when the file declares no version a built-in
    /// covers, and a write's default: the registry's first.
    pub fn fallback() -> Self {
        Identity::of(Builtin::fallback())
    }

    /// The first built-in of the fallback's transaction set at `version`.
    pub fn at(version: Version) -> Result<Self, UnknownBuiltin> {
        Identity::at_text(version.text())
    }

    /// The first built-in of the fallback's transaction set at the version
    /// `text` names; a text that names none is the registry's error.
    pub fn at_text(text: &str) -> Result<Self, UnknownBuiltin> {
        Identity::of_texts(None, Some(text), None)
    }

    /// The first built-in the texts name, in registry order: of the set
    /// `transaction` names, the fallback's when `None`, at `version` and of
    /// `guide`, any when `None`. So a guide alone finds its own version.
    pub fn of_texts(
        transaction: Option<&str>,
        version: Option<&str>,
        guide: Option<&str>,
    ) -> Result<Self, UnknownBuiltin> {
        let set = transaction.unwrap_or(Builtin::fallback().transaction.as_str());
        Builtin::named(set, version, guide).map(Identity::of)
    }
}

impl<'t> Identity<'t> {
    /// The identity of `builtin`.
    pub fn of(builtin: &'t Builtin) -> Self {
        Identity {
            transaction: builtin.transaction.as_str(),
            version: builtin.version,
            guide: builtin.guide.as_str(),
        }
    }
}

/// The built-in `identity` names, or the part of it no built-in covers.
pub fn builtin(identity: Identity<'_>) -> Result<&'static Builtin, UnknownBuiltin> {
    Builtin::named(
        identity.transaction,
        Some(identity.version.text()),
        Some(identity.guide),
    )
}

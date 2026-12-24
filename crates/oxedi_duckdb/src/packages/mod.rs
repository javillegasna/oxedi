//! A stack of package files a call gives: the files are read through
//! DuckDB's file system and the core composes and validates them.
//!
//! The last file is the top package and the others its pool, in any order.
//!
//! - `mod.rs`: reading the files ([`load`]) and composing them
//!   ([`stack_of`], pure over the bytes).
//! - `error.rs`: the errors of loading a stack.

mod error;

use std::sync::Arc;

use oxedi_core::api::{Spec, Validation, validate};

use crate::builtins::{Origin, SpecSchema};
use crate::error::ReadError;
use crate::files::FileSystem;
pub use error::{ListFault, PackagesError};

/// A stack that loads.
#[derive(Debug)]
pub struct GivenStack {
    /// The id of the top package.
    pub top: String,
    /// The spec the stack composes.
    pub spec: Arc<Spec>,
}

impl GivenStack {
    /// The schema of the stack's tables.
    pub fn schema(self) -> Result<SpecSchema, PackagesError> {
        let top = self.top;
        SpecSchema::of_spec(Origin::Packages, self.spec)
            .map_err(|source| PackagesError::Tables { top, source })
    }
}

/// Composes the stack of the package `files`, each a path with its bytes,
/// the last being the top.
pub fn stack_of(files: Vec<(String, Vec<u8>)>) -> Result<GivenStack, PackagesError> {
    let texts = files
        .iter()
        .map(|(file, bytes)| {
            std::str::from_utf8(bytes).map_err(|error| PackagesError::NotText {
                file: file.clone(),
                valid_up_to: error.valid_up_to(),
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let Some((top, pool)) = texts.split_last() else {
        return Err(PackagesError::Empty);
    };
    match validate(top, pool) {
        Validation::Yes(valid) => Ok(GivenStack {
            top: valid.top.id.to_string(),
            spec: Arc::clone(&valid.loaded.spec),
        }),
        Validation::No(source) => Err(PackagesError::Invalid {
            files: files.into_iter().map(|(file, _)| file).collect(),
            source,
        }),
    }
}

/// Reads each of `files` through `file_system`, then composes the stack.
pub fn load(files: Vec<String>, file_system: &FileSystem) -> Result<GivenStack, PackagesError> {
    let read = files
        .into_iter()
        .map(|file| match file_system.read_all(&file) {
            Ok(bytes) => Ok((file, bytes)),
            Err(error) => Err(read_failure(&file, error)),
        })
        .collect::<Result<Vec<_>, _>>()?;
    stack_of(read)
}

/// The failure to read `file`, as the step that failed and DuckDB's message.
fn read_failure(file: &str, error: ReadError) -> PackagesError {
    let (step, message) = match error {
        ReadError::Open { message, .. } => ("open", message),
        ReadError::Read { message, .. } => ("read", message),
        other => ("read", other.to_string()),
    };
    PackagesError::File {
        file: file.to_owned(),
        step,
        message,
    }
}

#[cfg(test)]
mod tests;

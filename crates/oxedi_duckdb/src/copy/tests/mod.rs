mod convert;
mod error;
mod input;
mod options;

use std::sync::Mutex;

use oxedi_core::api::Envelope;

use super::error::CopyError;
use super::{Bound, Edi835, X12};
use crate::builtins::Builtins;
use crate::function::Registered;

#[test]
fn each_registered_name_starts_its_own_messages() {
    let error = CopyError::Internal {
        message: "boom".to_owned(),
    };
    assert_eq!((X12::NAME, Edi835::NAME), ("x12", "edi835"));
    assert_eq!(
        X12::message(&error).to_str().ok(),
        Some("x12: internal error: boom")
    );
    assert_eq!(
        Edi835::message(&error).to_str().ok(),
        Some("edi835: internal error: boom")
    );
}

#[test]
fn a_bind_takes_one_file_and_refuses_a_different_one() {
    let bound = Bound {
        schema: Builtins::load().fallback().clone(),
        envelope: Envelope::new("ZZ", "SENDER", "ZZ", "RECEIVER", 19_724, 37_800),
        tables: Vec::new(),
        target: Mutex::new(None),
    };
    assert!(bound.claim("out.835").is_ok());
    assert!(bound.claim("out.835").is_ok());
    assert!(matches!(
        bound.claim("other.835"),
        Err(CopyError::SecondFile { ref path }) if path == "other.835"
    ));
    assert!(bound.empty_tables().is_empty());
}

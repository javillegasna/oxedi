//! Python binding of the EDI 835 parser core.
//!
//! Every class delegates to the core. The only logic of its own is the bridge
//! from the core's columns to Arrow record batches (module `arrow`) and back
//! for writing (module `import`), the conversion of diagnostics and write
//! findings to Python attributes (modules `diagnostic` and `write`), and the
//! loops open at each segment, read from the core's loop engine for adapters
//! to external validators (module `parse`).
//! Parsing, streaming and exporting run with the GIL released.
//! Every class, function and exception is also described for the stub
//! generator; the `stub_gen` binary writes the descriptions as
//! `python/oxedi/_core.pyi`. stubtest is what guards completeness: a
//! `#[pymethods]` block or `#[pyfunction]` without its `gen_stub` attribute
//! leaves the generated stub unchanged, so regenerating it shows no drift,
//! while stubtest reports the item as missing from the stub.

use pyo3::prelude::*;

/// Creates an exception of the `oxedi` package and describes it for the
/// stub of `oxedi._core`, the module that registers it.
macro_rules! native_exception {
    ($name:ident, $base:ty, $doc:literal) => {
        pyo3::create_exception!(oxedi, $name, $base, $doc);

        pyo3_stub_gen::inventory::submit! {
            pyo3_stub_gen::type_info::PyClassInfo {
                pyclass_name: stringify!($name),
                struct_id: std::any::TypeId::of::<$name>,
                getters: &[],
                setters: &[],
                module: Some("oxedi._core"),
                doc: $doc,
                bases: &[|| <$base as pyo3_stub_gen::PyStubType>::type_output()],
                has_eq: false,
                has_ord: false,
                has_hash: false,
                has_str: false,
                subclass: true,
            }
        }
    };
}

mod arrow;
mod auto;
mod diagnostic;
mod document;
mod element_source;
mod envelope_loop;
mod import;
mod json_arg;
mod kit;
mod mask;
mod parse;
mod read_table;
mod spec;
mod stream;
mod tables;
mod validate;
mod write;

/// Registers one member of the module.
type Register = fn(&Bound<'_, PyModule>) -> PyResult<()>;

/// The `oxedi._core` extension module.
#[pymodule]
#[pyo3(name = "_core")]
fn core_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    members().into_iter().try_for_each(|add| add(m))
}

/// Every exception, class and function of the module, one registration each.
fn members() -> [Register; 52] {
    [
        |m| m.add("ParseError", m.py().get_type::<document::ParseError>()),
        |m| m.add("SpecError", m.py().get_type::<spec::SpecError>()),
        |m| m.add_class::<auto::PyByAuto>(),
        |m| m.add_class::<auto::PyDelimitersAuto>(),
        |m| m.add_class::<auto::PySpecAuto>(),
        |m| m.add_class::<auto::PyGroupAuto>(),
        |m| m.add_class::<auto::PyTablesAuto>(),
        |m| m.add_class::<auto::PySegmentRangeAuto>(),
        |m| m.add_class::<auto::PyVersionAuto>(),
        |m| m.add_class::<auto::PyGuideAuto>(),
        |m| m.add_class::<diagnostic::PyDiagnostic>(),
        |m| m.add_class::<document::PyDelimiters>(),
        |m| m.add_class::<document::PyDocument>(),
        |m| m.add_class::<document::PySegment>(),
        |m| m.add_class::<element_source::PyElementSource>(),
        |m| m.add_class::<element_source::PyGroupSource>(),
        |m| m.add_class::<envelope_loop::PyEnvelopeLoop>(),
        |m| m.add_class::<kit::PyKitBroken>(),
        |m| m.add_class::<kit::PyCaseReport>(),
        |m| m.add_class::<kit::PyKitDifference>(),
        |m| m.add_class::<kit::PyKitDiffers>(),
        |m| m.add_class::<kit::PyKitEnd>(),
        |m| m.add_class::<kit::PyKitOutput>(),
        |m| m.add_class::<kit::PyKitPassed>(),
        |m| m.add_class::<kit::PyKitReport>(),
        |m| m.add_class::<mask::PyDateMode>(),
        |m| m.add_class::<mask::PyMask>(),
        |m| m.add_class::<validate::PyCapability>(),
        |m| m.add_class::<validate::PyChange>(),
        |m| m.add_class::<validate::PyChangeKind>(),
        |m| m.add_class::<validate::PyInvalid>(),
        |m| m.add_class::<validate::PyValid>(),
        |m| m.add_class::<parse::PyParseResult>(),
        |m| m.add_class::<read_table::PySegmentRange>(),
        |m| m.add_class::<spec::PySpec>(),
        |m| m.add_class::<spec::PyVersion>(),
        |m| m.add_class::<spec::PyTransactionSet>(),
        |m| m.add_class::<stream::PyBatch>(),
        |m| m.add_class::<stream::PyStream>(),
        |m| m.add_class::<tables::PyTable>(),
        |m| m.add_class::<tables::PyTableSet>(),
        |m| m.add_class::<tables::PyTables>(),
        |m| m.add_class::<write::PyEnvelope>(),
        |m| m.add_class::<write::PyWriteFinding>(),
        |m| wrap_pyfunction!(kit::kit_files, m).and_then(|f| m.add_function(f)),
        |m| wrap_pyfunction!(kit::run_kit, m).and_then(|f| m.add_function(f)),
        |m| wrap_pyfunction!(parse::parse, m).and_then(|f| m.add_function(f)),
        |m| wrap_pyfunction!(parse::parse_document, m).and_then(|f| m.add_function(f)),
        |m| wrap_pyfunction!(read_table::read_table, m).and_then(|f| m.add_function(f)),
        |m| wrap_pyfunction!(stream::stream, m).and_then(|f| m.add_function(f)),
        |m| wrap_pyfunction!(validate::validate_stack, m).and_then(|f| m.add_function(f)),
        |m| wrap_pyfunction!(write::write_tables, m).and_then(|f| m.add_function(f)),
    ]
}

// The description of the module that the `stub_gen` binary writes as
// `python/oxedi/_core.pyi`.
pyo3_stub_gen::define_stub_info_gatherer!(stub_info);

//! One file of the scan: read whole, indexed, checked against what the bind
//! settled and turned into the rows of the bound table.

use oxedi_core::api::{
    Builtin, ChosenSpec, ColumnData, Document, DocumentError, Identity, NestedType, ReadOptions,
    Table, TableSource, check_transaction, read,
};

use super::{Bound, BoundSpec, Rows, Source, every};
use crate::builtins::SpecSchema;
use crate::diagnostics;
use crate::error::ReadError;

/// Reads one file for the bound table: its rows, for `diagnostics` the
/// diagnostics of the file, for `file` its one row, or for `*` its tables.
pub(super) fn load(bound: &Bound, file: &str) -> Result<Rows, ReadError> {
    let bytes = bound.file_system.read_all(file)?;
    rows_of(bound, file, &bytes)
}

/// The rows of the bound table: one arm per source.
fn rows_of(bound: &Bound, file: &str, bytes: &[u8]) -> Result<Rows, ReadError> {
    let mut table = match &bound.source {
        Source::Every(nested) => return every::rows_of(bound, nested, file, bytes),
        Source::Diagnostics => diagnostics_of(bound, file, bytes),
        Source::Table(source) => table_of(bound, source, file, bytes),
    }?;
    // The vectors take binary buffers: a coded column (the loop names of
    // `edges`) is spelled out once per file.
    table.spell_out().map_err(|err| ReadError::Internal {
        message: format!("{file:?}: {err}"),
    })?;
    Ok(Rows::Table(table))
}

/// The diagnostics of a file read with every table filled: a text value too
/// large to store is a diagnostic of the table that would hold it.
fn diagnostics_of(bound: &Bound, file: &str, bytes: &[u8]) -> Result<Table, ReadError> {
    let options = ReadOptions {
        spec: bound.spec.choice(),
        delimiters: bound.delimiters,
        mask: bound.mask.as_ref(),
    };
    match read(bytes, options) {
        Ok(reading) => {
            of_bound_transaction(&bound.spec, reading.spec.builtin(), file, &reading.document)?;
            diagnostics::of_diagnostics(&reading.diagnostics)
        }
        Err(source) => unparsable(bound, file, bytes, source),
    }
}

/// A file indexed with the spec it chose, or the table a file that cannot be
/// parsed gives instead.
pub(super) enum Opened<'a> {
    Read(Document<'a>, ChosenSpec),
    Skipped(Table),
}

/// Indexes `bytes` and chooses the spec the bound call reads them with.
fn open<'a>(bound: &Bound, file: &str, bytes: &'a [u8]) -> Result<Opened<'a>, ReadError> {
    match bound.delimiters.document(bytes) {
        Ok(document) => {
            let chosen = bound.spec.choice().choose(document.segments());
            Ok(Opened::Read(document, chosen))
        }
        Err(source) => unparsable(bound, file, bytes, source).map(Opened::Skipped),
    }
}

/// A file opened once its spec is checked to project the bound table with
/// the bound columns, or what it gives when it cannot be parsed.
pub(super) fn checked<'a>(
    bound: &Bound,
    file: &str,
    bytes: &'a [u8],
) -> Result<Opened<'a>, ReadError> {
    let opened = open(bound, file, bytes)?;
    if let Opened::Read(document, chosen) = &opened {
        of_bound_transaction(&bound.spec, chosen.builtin(), file, document)?;
        if let (ChosenSpec::Builtin(builtin), BoundSpec::Declared { bound: identity }) =
            (chosen, &bound.spec)
        {
            check_schema(bound, file, identity, builtin)?;
        }
    }
    Ok(opened)
}

/// The rows `source` reads from a file. A table of the spec is read once
/// the file's spec is checked; one about the file itself binds no column of
/// a spec, so the transaction set is not checked.
fn table_of(
    bound: &Bound,
    source: &TableSource,
    file: &str,
    bytes: &[u8],
) -> Result<Table, ReadError> {
    let opened = if source.checks_transaction() {
        checked(bound, file, bytes)
    } else {
        open(bound, file, bytes)
    };
    let (document, chosen) = match opened? {
        Opened::Read(document, chosen) => (document, chosen),
        Opened::Skipped(table) => return Ok(table),
    };
    let (builtin, mask) = (bound.spec.builtin_of(&chosen), bound.mask.as_ref());
    (source.read(chosen.spec(), builtin, &document, mask)).map_err(|error| ReadError::Internal {
        message: format!("{file:?}: {error}"),
    })
}

/// What a file that cannot be parsed gives: its error, or with
/// `ignore_errors` an empty table, or for `diagnostics` the one row that
/// reports it.
fn unparsable(
    bound: &Bound,
    file: &str,
    bytes: &[u8],
    source: DocumentError,
) -> Result<Table, ReadError> {
    if bound.ignore_errors && !matches!(bound.source, Source::Diagnostics) {
        let empty =
            |(name, kind): &(String, NestedType)| (name.clone(), ColumnData::new(kind.clone()));
        let columns = bound.columns.iter().map(empty);
        return Ok(Table::with_columns(bound.table.clone(), columns));
    }
    let datum = source.datum(bytes).to_vec();
    let error = ReadError::Parse {
        file: file.to_owned(),
        source,
    };
    if bound.ignore_errors {
        return diagnostics::of_unparsable(&error, &datum, bound.binary);
    }
    Err(error)
}

/// The schema of `builtin`, which a file declared.
fn schema_of<'b>(
    bound: &'b Bound,
    file: &str,
    builtin: &'static Builtin,
) -> Result<&'b SpecSchema, ReadError> {
    bound
        .builtins
        .schema_of(builtin)
        .ok_or_else(|| ReadError::Internal {
            message: format!("{file:?}: no schema for version {}", builtin.version.text()),
        })
}

/// Refuses a file of another transaction set than the one the columns were
/// bound with, whatever version it declares or the call names. With no
/// version named, a file that chose a built-in of the bound transaction set
/// (an 835 at 4010) is checked against that built-in, as a read of it alone
/// is, so a wrong header code under its own version stays a diagnostic.
pub(super) fn of_bound_transaction(
    spec: &BoundSpec,
    chosen: Option<&'static Builtin>,
    file: &str,
    document: &Document<'_>,
) -> Result<(), ReadError> {
    let own = match (spec, chosen) {
        (BoundSpec::Declared { bound }, Some(declared))
            if declared.transaction.as_str() == bound.transaction =>
        {
            Some(declared.spec.as_ref())
        }
        _ => None,
    };
    let checked = match own {
        Some(spec) => spec,
        None => spec.columns_spec().map_err(|error| ReadError::Internal {
            message: format!("{file:?}: the bound built-in is not in the registry: {error}"),
        })?,
    };
    check_transaction(checked, document).map_err(|source| ReadError::OtherTransaction {
        file: file.to_owned(),
        source: Box::new(source),
    })
}

/// Refuses the built-in a file declared when it does not project the bound
/// table with the bound columns, or for `*` every table with the bound type.
fn check_schema(
    bound: &Bound,
    file: &str,
    identity: &Identity<'static>,
    declared: &'static Builtin,
) -> Result<(), ReadError> {
    let schema = schema_of(bound, file, declared)?;
    let same = match &bound.source {
        Source::Every(nested) => schema.every_type() == *nested,
        _ => (schema.table(&bound.table)).is_some_and(|table| table.columns == bound.columns),
    };
    if same {
        return Ok(());
    }
    Err(ReadError::SchemaMismatch {
        file: file.to_owned(),
        table: bound.table.clone(),
        declared: Box::new(Identity::of(declared)),
        bound: Box::new(*identity),
    })
}

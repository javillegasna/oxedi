//! The table a call of `read_835` returns: its name, its columns with their
//! DuckDB types and where its rows come from.

use oxedi_core::api::{
    ColumnType, Mask, RAW_COLUMN, ReservedTable, SegmentChoice, Spec, elements_columns, every_type,
    file_columns, segments_columns,
};

use crate::builtins::{SchemaTable, SpecSchema};
use crate::diagnostics;
use crate::error::ReadError;
use crate::options::{Options, TableChoice};
use crate::scan::{FileTable, Source};
use crate::types::SqlType;

/// The table `read_835` returns and its columns, settled by the options.
pub(crate) struct Shape {
    pub(crate) table: String,
    /// The columns of a flat table; none for `*`, typed by its source.
    pub(crate) columns: Vec<(String, ColumnType)>,
    pub(crate) types: Vec<SqlType>,
    pub(super) source: Source,
}

impl Shape {
    /// The shape of the table `options` names: the diagnostics, the file's,
    /// the segments', the elements', every table at once, or one of
    /// `builtin`'s tables, read for the segments the options choose.
    pub(super) fn of(builtin: &SpecSchema, options: &Options) -> Result<Shape, ReadError> {
        let name = table_name(builtin, &options.table_name)?;
        let shape = match ReservedTable::of(name) {
            Some(table) => {
                let (binary, mask) = (options.binary, options.mask.as_ref());
                Shape::reserved(table, builtin.spec(), binary, mask)
            }
            None => {
                let table = table_of(builtin, name)?;
                let columns = table.columns.clone();
                Shape::typed(&table.name, columns, options.binary, Source::Spec)
            }
        }?;
        // A range of segments is refused for a table with no row per segment.
        match shape.source.clone().of_segments(options.segments) {
            Some(source) => Ok(Shape { source, ..shape }),
            None => Err(ReadError::SegmentRangeTable { table: shape.table }),
        }
    }

    /// The shape of the table the extension itself returns under `table`'s
    /// name, for a read with `spec`.
    pub(crate) fn reserved(
        table: ReservedTable,
        spec: &Spec,
        binary: bool,
        mask: Option<&Mask>,
    ) -> Result<Shape, ReadError> {
        let name = table.name();
        match table {
            ReservedTable::Diagnostics => Ok(Shape {
                table: name.to_owned(),
                columns: diagnostics::columns(),
                types: diagnostics::types(binary)?,
                source: Source::Diagnostics,
            }),
            ReservedTable::File => {
                Shape::typed(name, file_columns(), binary, Source::About(FileTable::File))
            }
            ReservedTable::Segments => {
                let columns = segments_columns(mask);
                let source = Source::About(FileTable::Segments(SegmentChoice::Every));
                Shape::typed(name, columns, binary, source).map(Shape::with_blob_raw)
            }
            ReservedTable::Elements => {
                let source = Source::About(FileTable::Elements(SegmentChoice::Every));
                Shape::typed(name, elements_columns(mask), binary, source)
            }
            ReservedTable::Every => Ok(Shape {
                table: name.to_owned(),
                columns: Vec::new(),
                types: Vec::new(),
                source: Source::Every(every_type(spec)),
            }),
        }
    }

    /// The shape with the `raw` column a `BLOB` whatever `binary` says: the
    /// bytes of a piece are not text.
    fn with_blob_raw(mut self) -> Shape {
        let raw = self.columns.iter().position(|(name, _)| name == RAW_COLUMN);
        if let Some(slot) = raw.and_then(|at| self.types.get_mut(at)) {
            *slot = SqlType::Blob;
        }
        self
    }

    /// The shape of the table `table` with `columns`, each given its DuckDB
    /// type.
    fn typed(
        table: &str,
        columns: Vec<(String, ColumnType)>,
        binary: bool,
        source: Source,
    ) -> Result<Shape, ReadError> {
        let types = (columns.iter())
            .map(|(column, kind)| SqlType::of(table, column, *kind, binary))
            .collect::<Result<_, _>>()?;
        Ok(Shape {
            table: table.to_owned(),
            columns,
            types,
            source,
        })
    }
}

/// The schema of the table `name` of `builtin`; the core's error when the
/// spec defines no such table.
fn table_of<'a>(builtin: &'a SpecSchema, name: &str) -> Result<&'a SchemaTable, ReadError> {
    builtin.spec().require_table(name)?;
    builtin.table(name).ok_or_else(|| ReadError::Internal {
        message: format!(
            "the schema of {} lacks table {name:?}; it is built from the spec's tables, \
             so this is a bug: report it",
            builtin.origin().describe()
        ),
    })
}

/// The table `table_name` names, or the default table of `builtin`'s spec.
pub(super) fn table_name<'a>(
    builtin: &'a SpecSchema,
    choice: &'a TableChoice,
) -> Result<&'a str, ReadError> {
    match choice {
        TableChoice::Named(name) => Ok(name),
        TableChoice::SpecDefault => {
            builtin
                .spec()
                .default_table()
                .ok_or_else(|| ReadError::Internal {
                    message: format!(
                        "the spec of {} declares no default table",
                        builtin.origin().describe()
                    ),
                })
        }
    }
}

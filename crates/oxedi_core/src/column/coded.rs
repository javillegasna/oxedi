//! Coded columns: binary columns whose rows name one of a few listed texts,
//! kept as one `u32` code per row, and the typed append of a row that holds
//! codes and integers without checking each cell's type.

use std::sync::Arc;

use super::{Bitmap, Cell, CellError, Column, ColumnData, RowError, Table};

/// One value of a row appended with [`Table::push_coded`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coded {
    /// No value.
    Null,
    /// The index of a text in a coded column's list.
    Code(u32),
    /// An integer for an `Int64` column.
    Int64(i64),
}

/// Row `row` of a coded column: the text its code names.
pub(super) fn cell<'a>(codes: &[u32], texts: &'a [Box<[u8]>], row: usize) -> Option<Cell<'a>> {
    let code = usize::try_from(*codes.get(row)?).ok()?;
    texts.get(code).map(|text| Cell::Binary(text))
}

/// The code of `bytes` among `texts`, when it is one of them.
pub(super) fn code_of(texts: &[Box<[u8]>], bytes: &[u8]) -> Option<u32> {
    let at = texts.iter().position(|text| **text == *bytes)?;
    u32::try_from(at).ok()
}

impl ColumnData {
    /// An empty coded column over `texts`; it reads as a binary column.
    pub fn coded(texts: Arc<[Box<[u8]>]>) -> ColumnData {
        ColumnData {
            column: Column::Coded {
                codes: Vec::new(),
                texts,
            },
            validity: Bitmap::new(),
        }
    }

    /// An empty column of the same type and, when coded, the same texts.
    pub(super) fn emptied(&self) -> ColumnData {
        match &self.column {
            Column::Coded { texts, .. } => ColumnData::coded(Arc::clone(texts)),
            _ => ColumnData::new(self.kind()),
        }
    }

    /// A coded column spelled out as a binary column with the same rows and
    /// nulls, for a reader that takes binary buffers; `None` for any other
    /// column. Fails as [`ColumnData::push`] does when the texts would take
    /// the binary column past what `i32` offsets address.
    pub fn spelled(&self) -> Result<Option<ColumnData>, CellError> {
        if !matches!(self.column, Column::Coded { .. }) {
            return Ok(None);
        }
        let mut spelled = ColumnData::new(self.kind());
        for row in 0..self.len() {
            spelled.push(self.get(row).unwrap_or(Cell::Null))?;
        }
        Ok(Some(spelled))
    }

    /// Whether `value` can be appended: a code the column lists, an integer
    /// in an integer column, or a null.
    fn fits(&self, value: Coded) -> bool {
        match (&self.column, value) {
            (_, Coded::Null) | (Column::Int64 { .. }, Coded::Int64(_)) => true,
            (Column::Coded { texts, .. }, Coded::Code(code)) => {
                usize::try_from(code).is_ok_and(|code| code < texts.len())
            }
            _ => false,
        }
    }

    /// Appends a value [`ColumnData::fits`] accepted.
    fn push_fitting(&mut self, value: Coded) {
        match (&mut self.column, value) {
            (Column::Coded { codes, .. }, Coded::Code(code)) => codes.push(code),
            (Column::Int64 { values, .. }, Coded::Int64(value)) => values.push(value),
            _ => {
                self.push_null();
                return;
            }
        }
        self.validity.push(true);
    }
}

impl Table {
    /// Replaces every coded column by its binary spelling
    /// ([`ColumnData::spelled`]), for a reader that takes binary buffers.
    pub fn spell_out(&mut self) -> Result<(), RowError> {
        for (column, data) in &mut self.columns {
            let spelled = data.spelled().map_err(|source| RowError::Cell {
                table: self.name.clone(),
                column: column.clone(),
                source,
            })?;
            if let Some(spelled) = spelled {
                *data = spelled;
            }
        }
        Ok(())
    }

    /// Appends one row of codes and integers, one value per column in
    /// column order, without the per-cell checks of [`Table::push_row`]: a
    /// code is checked against its column's list, an integer against its
    /// column's type. Either every value is appended or, on error, none is.
    pub(crate) fn push_coded(&mut self, values: &[Coded]) -> Result<(), RowError> {
        if values.len() != self.columns.len() {
            return Err(RowError::Arity {
                table: self.name.clone(),
                expected: self.columns.len(),
                found: values.len(),
            });
        }
        let refused = self
            .columns
            .iter()
            .zip(values)
            .find(|((_, data), value)| !data.fits(**value));
        if let Some(((column, data), value)) = refused {
            return Err(self.refusal(column, data, *value));
        }
        self.make_room();
        for ((_, data), &value) in self.columns.iter_mut().zip(values) {
            data.push_fitting(value);
        }
        self.rows += 1;
        Ok(())
    }

    /// The error of `value`, which column `column` (`data`) does not take:
    /// a code past a coded column's list is not listed, any other value has
    /// the wrong type.
    fn refusal(&self, column: &str, data: &ColumnData, value: Coded) -> RowError {
        let source = match (&data.column, value) {
            (Column::Coded { texts, .. }, Coded::Code(code)) => CellError::NotListed {
                texts: texts.len(),
                value: format!("code {code}"),
            },
            _ => CellError::TypeMismatch {
                column: data.kind(),
                cell: value.kind_name(),
                value: value.raw_text(),
            },
        };
        RowError::Cell {
            table: self.name.clone(),
            column: column.to_owned(),
            source,
        }
    }
}

impl Coded {
    fn kind_name(self) -> &'static str {
        match self {
            Coded::Null => Cell::Null.kind_name(),
            Coded::Code(_) => "code",
            Coded::Int64(_) => Cell::Int64(0).kind_name(),
        }
    }

    fn raw_text(self) -> String {
        match self {
            Coded::Null => Cell::Null.raw_text(),
            Coded::Code(code) => code.to_string(),
            Coded::Int64(value) => value.to_string(),
        }
    }
}

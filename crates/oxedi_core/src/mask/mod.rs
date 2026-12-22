//! A keyed mask for the columns that hold patient data.
//!
//! Text is replaced by a keyed digest, so the same value under the same key
//! always gives the same token and nothing can be recovered without the key.
//! Dates are reduced to their year, shifted by a per-seed number of days, or
//! kept.
//!
//! - `error.rs`: [`MaskError`] and [`ColumnListError`].
//! - `columns.rs`: the columns a mask lists to show and to hide, checked
//!   against a spec.
//! - `Phi` and `DateMode` are defined in `vocabulary`; this module adds
//!   `DateMode::parse`.
//! - `tests.rs`: known answers for the digest and the date arithmetic.

mod columns;
mod error;
#[cfg(test)]
mod tests;

use std::fmt;

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

pub(crate) use columns::{ColumnLists, Listed};
pub use error::{ColumnListError, MaskError, Unlistable};

use crate::spec::Spec;
use crate::vocabulary::{DateMode, Phi, Vocabulary};

impl DateMode {
    /// Reads `year`, `shift` or `keep`.
    pub fn parse(text: &str) -> Result<DateMode, MaskError> {
        DateMode::from_word(text).ok_or_else(|| MaskError::UnknownDateMode {
            given: text.to_string(),
        })
    }
}

/// A key, a date mode and the columns listed to show and to hide.
#[derive(Clone)]
pub struct Mask {
    key: Vec<u8>,
    dates: DateMode,
    columns: ColumnLists,
}

impl fmt::Debug for Mask {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Mask {{ key: <{} bytes>, dates: {:?}, show: {}, hide: {} }}",
            self.key.len(),
            self.dates,
            self.show_count(),
            self.hide_count()
        )
    }
}

/// The farthest a draw moves a date, in days, back or forward: half a year.
const SHIFT_REACH: i32 = 182;
/// How many draws there are: one per day from `SHIFT_REACH` back to
/// `SHIFT_REACH` forward, 0 included.
const SHIFT_DRAWS: u32 = 365;
/// The days a draw of 0 moves instead: one past the reach, a value no draw gives.
const SHIFT_INSTEAD_OF_NONE: i32 = SHIFT_REACH + 1;

impl Mask {
    /// The shortest key accepted.
    pub const MIN_KEY: usize = 16;

    /// Builds a mask; a key shorter than [`Mask::MIN_KEY`] is refused.
    pub fn new(key: &[u8], dates: DateMode) -> Result<Mask, MaskError> {
        if key.len() < Self::MIN_KEY {
            return Err(MaskError::ShortKey { length: key.len() });
        }
        Ok(Mask {
            key: key.to_vec(),
            dates,
            columns: ColumnLists::default(),
        })
    }

    /// The same mask with the columns `show` names read as without a mask
    /// and those `hide` names masked by their type (text a token, a date by
    /// the date mode, any other value null), whatever the spec says; a
    /// hide masks its own column only, and changes no other column and no
    /// diagnostic. Each name is
    /// `table.column` of a declared or automatic table of `spec`; a name that
    /// is not, or that is in both lists, is refused, and a column that holds
    /// structure is accepted and changes nothing. A reading applies a listed
    /// column only where its column of that name reads what the listed one
    /// read in `spec`.
    pub fn with_columns(
        self,
        spec: &Spec,
        show: &[&str],
        hide: &[&str],
    ) -> Result<Mask, ColumnListError> {
        let columns = ColumnLists::checked(spec, show, hide)?;
        Ok(Mask { columns, ..self })
    }

    /// The date mode.
    pub fn dates(&self) -> DateMode {
        self.dates
    }

    /// How many columns the mask shows.
    pub fn show_count(&self) -> usize {
        self.columns.count(Listed::Show)
    }

    /// How many columns the mask hides.
    pub fn hide_count(&self) -> usize {
        self.columns.count(Listed::Hide)
    }

    /// The columns listed to show and to hide.
    pub(crate) fn columns(&self) -> &ColumnLists {
        &self.columns
    }

    /// The token for a text value: the first 8 bytes of
    /// `HMAC-SHA256(key, kind 0x00 value)` as 16 lowercase hex characters.
    pub fn text(&self, kind: Phi, value: &[u8]) -> [u8; 16] {
        let digest = self.digest(kind.word().as_bytes(), value);
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let nibbles = digest
            .iter()
            .take(8)
            .flat_map(|byte| [byte >> 4, byte & 0x0f]);
        let mut out = [b'0'; 16];
        for (slot, nibble) in out.iter_mut().zip(nibbles) {
            *slot = HEX[usize::from(nibble)];
        }
        out
    }

    /// The days a row's dates move by, from a seed: at most `SHIFT_REACH`
    /// back or `SHIFT_INSTEAD_OF_NONE` forward, and never 0.
    pub fn shift_days(&self, seed: &[u8]) -> i32 {
        let digest = self.digest(b"shift", seed);
        let head = [digest[0], digest[1], digest[2], digest[3]];
        // Remainder is below `SHIFT_DRAWS`, so the conversion cannot fail.
        match i32::try_from(u32::from_be_bytes(head) % SHIFT_DRAWS).unwrap_or(0) - SHIFT_REACH {
            // A draw of 0 would keep every date as written.
            0 => SHIFT_INSTEAD_OF_NONE,
            days => days,
        }
    }

    fn digest(&self, tag: &[u8], value: &[u8]) -> [u8; 32] {
        let mut message = Vec::with_capacity(tag.len() + 1 + value.len());
        message.extend_from_slice(tag);
        message.push(0);
        message.extend_from_slice(value);
        hmac_sha256(&self.key, &message)
    }
}

/// HMAC-SHA256 of `message` under `key`.
fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    // HMAC accepts a key of any length, so construction cannot fail.
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(key) else {
        return [0; 32];
    };
    mac.update(message);
    mac.finalize().into_bytes().into()
}

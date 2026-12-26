//! The mask `mask_key`, `mask_dates`, `mask_show` and `mask_hide` ask for.

use oxedi_core::api::{DateMode, Mask, Spec};

use crate::error::ReadError;

/// The mask a call asks for, with the columns it lists to show and to hide
/// as given: they are checked once the spec of the call is known.
#[derive(Debug, Clone)]
pub struct MaskOption {
    mask: Mask,
    show: Vec<String>,
    hide: Vec<String>,
}

impl MaskOption {
    /// The mask with its listed columns, each checked by the core to be a
    /// column of a table of `spec`.
    pub fn over(&self, spec: &Spec) -> Result<Mask, ReadError> {
        (self.mask.clone())
            .with_columns(spec, &names(&self.show), &names(&self.hide))
            .map_err(|source| ReadError::MaskColumns { source })
    }
}

/// The names of a list, as the core takes them.
fn names(list: &[String]) -> Vec<&str> {
    list.iter().map(String::as_str).collect()
}

/// The mask the key and date mode ask for: none without a key, and a date
/// mode without a key is refused.
pub(super) fn mask_of(
    key: Option<String>,
    dates: Option<String>,
) -> Result<Option<Mask>, ReadError> {
    let Some(key) = key else {
        return match dates {
            Some(dates) => Err(ReadError::MaskDatesWithoutKey { dates }),
            None => Ok(None),
        };
    };
    let dates = match dates {
        Some(dates) => DateMode::parse(&dates).map_err(|source| ReadError::Mask {
            name: "mask_dates",
            source,
        })?,
        None => DateMode::Year,
    };
    Mask::new(key.as_bytes(), dates)
        .map(Some)
        .map_err(|source| ReadError::Mask {
            name: "mask_key",
            source,
        })
}

/// `mask` with the columns `mask_show` and `mask_hide` list, each `None`
/// when left out; a list without a mask is refused.
pub(super) fn listing(
    mask: Option<Mask>,
    show: Option<Vec<String>>,
    hide: Option<Vec<String>>,
) -> Result<Option<MaskOption>, ReadError> {
    let without_key = |name| Err(ReadError::MaskColumnsWithoutKey { name });
    match (mask, show, hide) {
        (Some(mask), show, hide) => Ok(Some(MaskOption {
            mask,
            show: show.unwrap_or_default(),
            hide: hide.unwrap_or_default(),
        })),
        (None, Some(_), _) => without_key("mask_show"),
        (None, None, Some(_)) => without_key("mask_hide"),
        (None, None, None) => Ok(None),
    }
}

//! The shape of the mask errors.

use super::{Place, Problem};
use crate::mask::{ColumnListError, MaskError};

problem!(MaskError [ShortKey, UnknownDateMode] _this => {
        Place::Nowhere
});

problem!(ColumnListError [NoDot, UnknownTable, Unlistable, UnknownColumn, BothLists] _this => {
        Place::Nowhere
});

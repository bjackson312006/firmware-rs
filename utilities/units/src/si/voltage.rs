use super::{
    dims::{
        VoltageDim
    },
    prefixes::{
        quantity::{Quantity, sealed, Prefixed},
        prefix,
    }
};

#[repr(transparent)]
pub struct Kilovolts(Quantity<VoltageDim, prefix::Kilo>);
impl sealed::Sealed for Kilovolts {}

// SAFETY: transparent over `Quantity<VoltageDim, prefix::Kilo>`.
unsafe impl Prefixed for Kilovolts { type Dim = VoltageDim; type P = prefix::Kilo; }
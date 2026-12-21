use super::{
    dims::{
        VoltageDim
    },
    prefixes::{
        quantity::{Quantity, sealed, Prefixed},
        Prefix,
    },
    prefixes,
};

#[repr(transparent)]
pub struct Exavolts(Quantity<VoltageDim, prefixes::Exa>);
impl sealed::Sealed for Exavolts {}
// SAFETY: transparent over `Quantity<VoltageDim, prefix::Exa>`.
unsafe impl Prefixed for Exavolts { type Dim = VoltageDim; type P = prefixes::Exa; }

#[repr(transparent)]
pub struct Petavolts(Quantity<VoltageDim, prefixes::Peta>);
impl sealed::Sealed for Petavolts {}
// SAFETY: transparent over `Quantity<VoltageDim, prefix::Peta>`.
unsafe impl Prefixed for Petavolts { type Dim = VoltageDim; type P = prefixes::Peta; }

#[repr(transparent)]
pub struct Teravolts(Quantity<VoltageDim, prefixes::Tera>);
impl sealed::Sealed for Teravolts {}
// SAFETY: transparent over `Quantity<VoltageDim, prefix::Tera>`.
unsafe impl Prefixed for Teravolts { type Dim = VoltageDim; type P = prefixes::Tera; }

#[repr(transparent)]
pub struct Gigavolts(Quantity<VoltageDim, prefixes::Giga>);
impl sealed::Sealed for Gigavolts {}
// SAFETY: transparent over `Quantity<VoltageDim, prefix::Deca>`.
unsafe impl Prefixed for Gigavolts { type Dim = VoltageDim; type P = prefixes::Giga; }

#[repr(transparent)]
pub struct Megavolts(Quantity<VoltageDim, prefixes::Mega>);
impl sealed::Sealed for Megavolts {}
// SAFETY: transparent over `Quantity<VoltageDim, prefix::Mega>`.
unsafe impl Prefixed for Megavolts { type Dim = VoltageDim; type P = prefixes::Mega; }

#[repr(transparent)]
pub struct Kilovolts(Quantity<VoltageDim, prefixes::Kilo>);
impl sealed::Sealed for Kilovolts {}
// SAFETY: transparent over `Quantity<VoltageDim, prefix::Kilo>`.
unsafe impl Prefixed for Kilovolts { type Dim = VoltageDim; type P = prefixes::Kilo; }

#[repr(transparent)]
pub struct Hectovolts(Quantity<VoltageDim, prefixes::Hecto>);
impl sealed::Sealed for Hectovolts {}
// SAFETY: transparent over `Quantity<VoltageDim, prefix::Hecto>`.
unsafe impl Prefixed for Hectovolts { type Dim = VoltageDim; type P = prefixes::Hecto; }

#[repr(transparent)]
pub struct Decavolts(Quantity<VoltageDim, prefixes::Deca>);
impl sealed::Sealed for Decavolts {}
// SAFETY: transparent over `Quantity<VoltageDim, prefix::Deca>`.
unsafe impl Prefixed for Decavolts { type Dim = VoltageDim; type P = prefixes::Deca; }

#[repr(transparent)]
pub struct Volts(Quantity<VoltageDim, prefixes::Base>);
impl sealed::Sealed for Volts {}
// SAFETY: transparent over `Quantity<VoltageDim, prefix::Base>`.
unsafe impl Prefixed for Volts { type Dim = VoltageDim; type P = prefixes::Base; }

#[repr(transparent)]
pub struct Decivolts(Quantity<VoltageDim, prefixes::Deci>);
impl sealed::Sealed for Decivolts {}
// SAFETY: transparent over `Quantity<VoltageDim, prefix::Deci>`.
unsafe impl Prefixed for Decivolts { type Dim = VoltageDim; type P = prefixes::Deci; }

#[repr(transparent)]
pub struct Centivolts(Quantity<VoltageDim, prefixes::Centi>);
impl sealed::Sealed for Centivolts {}
// SAFETY: transparent over `Quantity<VoltageDim, prefix::Centi>`.
unsafe impl Prefixed for Centivolts { type Dim = VoltageDim; type P = prefixes::Centi; }

#[repr(transparent)]
pub struct Millivolts(Quantity<VoltageDim, prefixes::Milli>);
impl sealed::Sealed for Millivolts {}
// SAFETY: transparent over `Quantity<VoltageDim, prefix::Milli>`.
unsafe impl Prefixed for Millivolts { type Dim = VoltageDim; type P = prefixes::Milli; }

#[repr(transparent)]
pub struct Microvolts(Quantity<VoltageDim, prefixes::Micro>);
impl sealed::Sealed for Microvolts {}
// SAFETY: transparent over `Quantity<VoltageDim, prefix::Micro>`.
unsafe impl Prefixed for Microvolts { type Dim = VoltageDim; type P = prefixes::Micro; }

#[repr(transparent)]
pub struct Nanovolts(Quantity<VoltageDim, prefixes::Nano>);
impl sealed::Sealed for Nanovolts {}
// SAFETY: transparent over `Quantity<VoltageDim, prefix::Nano>`.
unsafe impl Prefixed for Nanovolts { type Dim = VoltageDim; type P = prefixes::Nano; }

#[repr(transparent)]
pub struct Picovolts(Quantity<VoltageDim, prefixes::Pico>);
impl sealed::Sealed for Picovolts {}
// SAFETY: transparent over `Quantity<VoltageDim, prefix::Pico>`.
unsafe impl Prefixed for Picovolts { type Dim = VoltageDim; type P = prefixes::Pico; }

#[repr(transparent)]
pub struct Femtovolts(Quantity<VoltageDim, prefixes::Femto>);
impl sealed::Sealed for Femtovolts {}
// SAFETY: transparent over `Quantity<VoltageDim, prefix::Femto>`.
unsafe impl Prefixed for Femtovolts { type Dim = VoltageDim; type P = prefixes::Femto; }

#[repr(transparent)]
pub struct Attovolts(Quantity<VoltageDim, prefixes::Atto>);
impl sealed::Sealed for Attovolts {}
// SAFETY: transparent over `Quantity<VoltageDim, prefix::Atto>`.
unsafe impl Prefixed for Attovolts { type Dim = VoltageDim; type P = prefixes::Atto; }
use crate::si::SiUnit;
use crate::dims::{CelsiusDim, Quantity, Dimension, MulDim, MulOutput, DivDim, DivOutput, AddDim, SubDim, AddOutput, SubOutput};
use core::ops::{Mul, Div, Add, Sub};

/// A single celsius point.
#[repr(transparent)]
#[derive(Copy, Clone, Debug)]
pub struct Celsius { base: SiUnit<CelsiusDim> }

impl core::fmt::Display for Celsius {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} °C", self.as_celsius())
    }
}

/// SAFETY: [Celsius] uses `#[repr(transparent)]` with an inner of type `SiUnit<Self::Dim>`
unsafe impl Quantity for Celsius { type Dim = CelsiusDim; }
impl Dimension for CelsiusDim { type Quantity = Celsius; }

/// Constructors.
impl Celsius {
    const fn si(q: SiUnit<CelsiusDim>) -> Self { Self { base: q } }
    pub const fn from_exacelsius(q: f32) -> Self { Self::si(SiUnit::from_exa(q)) }
    pub const fn from_petacelsius(q: f32) -> Self { Self::si(SiUnit::from_peta(q)) }
    pub const fn from_teracelsius(q: f32) -> Self { Self::si(SiUnit::from_tera(q)) }
    pub const fn from_gigacelsius(q: f32) -> Self { Self::si(SiUnit::from_giga(q)) }
    pub const fn from_megacelsius(q: f32) -> Self { Self::si(SiUnit::from_mega(q)) }
    pub const fn from_kilocelsius(q: f32) -> Self { Self::si(SiUnit::from_kilo(q)) }
    pub const fn from_hectocelsius(q: f32) -> Self { Self::si(SiUnit::from_hecto(q)) }
    pub const fn from_decacelsius(q: f32) -> Self { Self::si(SiUnit::from_deca(q)) }
    pub const fn from_celsius(q: f32) -> Self { Self::si(SiUnit::from_base(q)) }
    pub const fn from_decicelsius(q: f32) -> Self { Self::si(SiUnit::from_deci(q)) }
    pub const fn from_centicelsius(q: f32) -> Self { Self::si(SiUnit::from_centi(q)) }
    pub const fn from_millicelsius(q: f32) -> Self { Self::si(SiUnit::from_milli(q)) }
    pub const fn from_microcelsius(q: f32) -> Self { Self::si(SiUnit::from_micro(q)) }
    pub const fn from_nanocelsius(q: f32) -> Self { Self::si(SiUnit::from_nano(q)) }
    pub const fn from_picocelsius(q: f32) -> Self { Self::si(SiUnit::from_pico(q)) }
    pub const fn from_femtocelsius(q: f32) -> Self { Self::si(SiUnit::from_femto(q)) }
    pub const fn from_attocelsius(q: f32) -> Self { Self::si(SiUnit::from_atto(q)) }
}

/// Non-consuming scalers.
impl Celsius {
    pub const fn as_exacelsius(&self) -> f32 { self.base.as_exa() }
    pub const fn as_petacelsius(&self) -> f32 { self.base.as_peta() }
    pub const fn as_teracelsius(&self) -> f32 { self.base.as_tera() }
    pub const fn as_gigacelsius(&self) -> f32 { self.base.as_giga() }
    pub const fn as_megacelsius(&self) -> f32 { self.base.as_mega() }
    pub const fn as_kilocelsius(&self) -> f32 { self.base.as_kilo() }
    pub const fn as_hectocelsius(&self) -> f32 { self.base.as_hecto()}
    pub const fn as_decacelsius(&self) -> f32 { self.base.as_deca()}
    pub const fn as_celsius(&self) -> f32 { self.base.as_base() }
    pub const fn as_decicelsius(&self) -> f32 { self.base.as_deci() }
    pub const fn as_centicelsius(&self) -> f32 { self.base.as_centi() }
    pub const fn as_millicelsius(&self) -> f32 { self.base.as_milli() }
    pub const fn as_microcelsius(&self) -> f32 { self.base.as_micro() }
    pub const fn as_nanocelsius(&self) -> f32 { self.base.as_nano() }
    pub const fn as_picocelsius(&self) -> f32 { self.base.as_pico() }
    pub const fn as_femtocelsius(&self) -> f32 { self.base.as_femto() }
    pub const fn as_attocelsius(&self) -> f32 { self.base.as_atto() }
}

/// Consuming scalers.
impl Celsius {
    pub const fn into_exacelsius(self) -> f32 { self.base.into_exa() }
    pub const fn into_petacelsius(self) -> f32 { self.base.into_peta() }
    pub const fn into_teracelsius(self) -> f32 { self.base.into_tera() }
    pub const fn into_gigacelsius(self) -> f32 { self.base.into_giga() }
    pub const fn into_megacelsius(self) -> f32 { self.base.into_mega() }
    pub const fn into_kilocelsius(self) -> f32 { self.base.into_kilo() }
    pub const fn into_hectocelsius(self) -> f32 { self.base.into_hecto() }
    pub const fn into_decacelsius(self) -> f32 { self.base.into_deca() }
    pub const fn into_celsius(self) -> f32 { self.base.into_base() }
    pub const fn into_decicelsius(self) -> f32 { self.base.into_deci() }
    pub const fn into_centicelsius(self) -> f32 { self.base.into_centi() }
    pub const fn into_millicelsius(self) -> f32 { self.base.into_milli() }
    pub const fn into_microcelsius(self) -> f32 { self.base.into_micro() }
    pub const fn into_nanocelsius(self) -> f32 { self.base.into_nano() }
    pub const fn into_picocelsius(self) -> f32 { self.base.into_pico() }
    pub const fn into_femtocelsius(self) -> f32 { self.base.into_femto() }
    pub const fn into_attocelsius(self) -> f32 { self.base.into_atto() }
}

impl From<Celsius> for f32 {
    /// Converts the [`Celsius`] into a [`f32`] in base units.
    fn from(u: Celsius) -> Self {
        u.into_celsius()
    }
}

impl Celsius {
    pub const fn add<Rhs: Quantity>(self, rhs: Rhs) -> AddOutput<Self, Rhs>
    where CelsiusDim: AddDim<Rhs::Dim>, <CelsiusDim as AddDim<Rhs::Dim>>::Output: Dimension,
    { crate::dims::add(self, rhs) }

    pub const fn sub<Rhs: Quantity>(self, rhs: Rhs) -> SubOutput<Self, Rhs>
    where CelsiusDim: SubDim<Rhs::Dim>, <CelsiusDim as SubDim<Rhs::Dim>>::Output: Dimension,
    { crate::dims::sub(self, rhs) }
}

impl<R: Quantity> Add<R> for Celsius
where CelsiusDim: AddDim<R::Dim>, <CelsiusDim as AddDim<R::Dim>>::Output: Dimension,
{
    type Output = AddOutput<Self, R>;
    fn add(self, rhs: R) -> Self::Output { Celsius::add(self, rhs) }
}

impl<R: Quantity> Sub<R> for Celsius
where CelsiusDim: SubDim<R::Dim>, <CelsiusDim as SubDim<R::Dim>>::Output: Dimension,
{
    type Output = SubOutput<Self, R>;
    fn sub(self, rhs: R) -> Self::Output { Celsius::sub(self, rhs) }
}

impl Celsius {
    pub const fn mul<Rhs: Quantity>(self, rhs: Rhs) -> MulOutput<Self, Rhs>
    where CelsiusDim: MulDim<Rhs::Dim>, <CelsiusDim as MulDim<Rhs::Dim>>::Output: Dimension,
    { crate::dims::mul(self, rhs) }
}

impl<R: Quantity> Mul<R> for Celsius
where CelsiusDim: MulDim<R::Dim>, <CelsiusDim as MulDim<R::Dim>>::Output: Dimension,
{
    type Output = MulOutput<Self, R>;
    fn mul(self, rhs: R) -> Self::Output { Celsius::mul(self, rhs) }
}

impl Celsius {
    pub const fn div<Rhs: Quantity>(self, rhs: Rhs) -> DivOutput<Self, Rhs>
    where CelsiusDim: DivDim<Rhs::Dim>, <CelsiusDim as DivDim<Rhs::Dim>>::Output: Dimension,
    { crate::dims::div(self, rhs) }
}

impl<R: Quantity> Div<R> for Celsius
where CelsiusDim: DivDim<R::Dim>, <CelsiusDim as DivDim<R::Dim>>::Output: Dimension,
{
    type Output = DivOutput<Self, R>;
    fn div(self, rhs: R) -> Self::Output { Celsius::div(self, rhs) }
}

/// Mean average impls.
impl Celsius {
    /// Returns the mean of `temps`, or `None` if `temps` is empty.
    pub const fn means(temps: &[Celsius]) -> Option<Self> {
        if temps.is_empty() { return None; }
        let reference = temps[0].as_celsius();
        let mut total_change = 0.0_f32;
        let mut i = 1;
        while i < temps.len() {
            total_change += temps[i].as_celsius() - reference;
            i += 1;
        }
        Some(Self::from_celsius(reference + total_change / temps.len() as f32))
    }

    /// Computes the mean of `self` with `temp`.
    pub const fn mean(&self, temp: &Celsius) -> Celsius {
        Self::from_celsius(self.as_celsius().midpoint(temp.as_celsius()))
    }
}

use crate::Kelvin;
/// Kelvin converters.
impl Celsius {
    const KELVIN_OFFSET: f32 = 273.15;
    pub const fn as_kelvin(&self) -> Kelvin { Kelvin::from_kelvin(self.as_celsius() + Self::KELVIN_OFFSET) }
    pub const fn into_kelvin(self) -> Kelvin { Kelvin::from_kelvin(self.into_celsius() + Self::KELVIN_OFFSET) }
}
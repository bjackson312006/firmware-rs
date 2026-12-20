use crate::si::SiUnit;
use crate::dims::{KelvinDim, Quantity, Dimension, MulDim, MulOutput, DivDim, DivOutput, AddDim, SubDim, AddOutput, SubOutput};
use core::ops::{Mul, Div, Add, Sub};

/// A single kelvin point.
#[repr(transparent)]
#[derive(Copy, Clone, Debug)]
pub struct Kelvin { base: SiUnit<KelvinDim> }

impl core::fmt::Display for Kelvin {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} K", self.as_kelvin())
    }
}

/// SAFETY: [Kelvin] uses `#[repr(transparent)]` with an inner of type `SiUnit<Self::Dim>`
unsafe impl Quantity for Kelvin { type Dim = KelvinDim; }
impl Dimension for KelvinDim { type Quantity = Kelvin; }

/// Constructors.
impl Kelvin {
    const fn si(q: SiUnit<KelvinDim>) -> Self { Self { base: q } }
    pub const fn from_exakelvin(q: f32) -> Self { Self::si(SiUnit::from_exa(q)) }
    pub const fn from_petakelvin(q: f32) -> Self { Self::si(SiUnit::from_peta(q)) }
    pub const fn from_terakelvin(q: f32) -> Self { Self::si(SiUnit::from_tera(q)) }
    pub const fn from_gigakelvin(q: f32) -> Self { Self::si(SiUnit::from_giga(q)) }
    pub const fn from_megakelvin(q: f32) -> Self { Self::si(SiUnit::from_mega(q)) }
    pub const fn from_kilokelvin(q: f32) -> Self { Self::si(SiUnit::from_kilo(q)) }
    pub const fn from_hectokelvin(q: f32) -> Self { Self::si(SiUnit::from_hecto(q)) }
    pub const fn from_decakelvin(q: f32) -> Self { Self::si(SiUnit::from_deca(q)) }
    pub const fn from_kelvin(q: f32) -> Self { Self::si(SiUnit::from_base(q)) }
    pub const fn from_decikelvin(q: f32) -> Self { Self::si(SiUnit::from_deci(q)) }
    pub const fn from_centikelvin(q: f32) -> Self { Self::si(SiUnit::from_centi(q)) }
    pub const fn from_millikelvin(q: f32) -> Self { Self::si(SiUnit::from_milli(q)) }
    pub const fn from_microkelvin(q: f32) -> Self { Self::si(SiUnit::from_micro(q)) }
    pub const fn from_nanokelvin(q: f32) -> Self { Self::si(SiUnit::from_nano(q)) }
    pub const fn from_picokelvin(q: f32) -> Self { Self::si(SiUnit::from_pico(q)) }
    pub const fn from_femtokelvin(q: f32) -> Self { Self::si(SiUnit::from_femto(q)) }
    pub const fn from_attokelvin(q: f32) -> Self { Self::si(SiUnit::from_atto(q)) }
}

/// Non-consuming scalers.
impl Kelvin {
    pub const fn as_exakelvin(&self) -> f32 { self.base.as_exa() }
    pub const fn as_petakelvin(&self) -> f32 { self.base.as_peta() }
    pub const fn as_terakelvin(&self) -> f32 { self.base.as_tera() }
    pub const fn as_gigakelvin(&self) -> f32 { self.base.as_giga() }
    pub const fn as_megakelvin(&self) -> f32 { self.base.as_mega() }
    pub const fn as_kilokelvin(&self) -> f32 { self.base.as_kilo() }
    pub const fn as_hectokelvin(&self) -> f32 { self.base.as_hecto()}
    pub const fn as_decakelvin(&self) -> f32 { self.base.as_deca()}
    pub const fn as_kelvin(&self) -> f32 { self.base.as_base() }
    pub const fn as_decikelvin(&self) -> f32 { self.base.as_deci() }
    pub const fn as_centikelvin(&self) -> f32 { self.base.as_centi() }
    pub const fn as_millikelvin(&self) -> f32 { self.base.as_milli() }
    pub const fn as_microkelvin(&self) -> f32 { self.base.as_micro() }
    pub const fn as_nanokelvin(&self) -> f32 { self.base.as_nano() }
    pub const fn as_picokelvin(&self) -> f32 { self.base.as_pico() }
    pub const fn as_femtokelvin(&self) -> f32 { self.base.as_femto() }
    pub const fn as_attokelvin(&self) -> f32 { self.base.as_atto() }
}

/// Consuming scalers.
impl Kelvin {
    pub const fn into_exakelvin(self) -> f32 { self.base.into_exa() }
    pub const fn into_petakelvin(self) -> f32 { self.base.into_peta() }
    pub const fn into_terakelvin(self) -> f32 { self.base.into_tera() }
    pub const fn into_gigakelvin(self) -> f32 { self.base.into_giga() }
    pub const fn into_megakelvin(self) -> f32 { self.base.into_mega() }
    pub const fn into_kilokelvin(self) -> f32 { self.base.into_kilo() }
    pub const fn into_hectokelvin(self) -> f32 { self.base.into_hecto() }
    pub const fn into_decakelvin(self) -> f32 { self.base.into_deca() }
    pub const fn into_kelvin(self) -> f32 { self.base.into_base() }
    pub const fn into_decikelvin(self) -> f32 { self.base.into_deci() }
    pub const fn into_centikelvin(self) -> f32 { self.base.into_centi() }
    pub const fn into_millikelvin(self) -> f32 { self.base.into_milli() }
    pub const fn into_microkelvin(self) -> f32 { self.base.into_micro() }
    pub const fn into_nanokelvin(self) -> f32 { self.base.into_nano() }
    pub const fn into_picokelvin(self) -> f32 { self.base.into_pico() }
    pub const fn into_femtokelvin(self) -> f32 { self.base.into_femto() }
    pub const fn into_attokelvin(self) -> f32 { self.base.into_atto() }
}

impl From<Kelvin> for f32 {
    /// Converts the [`Kelvin`] into a [`f32`] in base units.
    fn from(u: Kelvin) -> Self {
        u.into_kelvin()
    }
}

impl Kelvin {
    pub const fn add<Rhs: Quantity>(self, rhs: Rhs) -> AddOutput<Self, Rhs>
    where KelvinDim: AddDim<Rhs::Dim>, <KelvinDim as AddDim<Rhs::Dim>>::Output: Dimension,
    { crate::dims::add(self, rhs) }

    pub const fn sub<Rhs: Quantity>(self, rhs: Rhs) -> SubOutput<Self, Rhs>
    where KelvinDim: SubDim<Rhs::Dim>, <KelvinDim as SubDim<Rhs::Dim>>::Output: Dimension,
    { crate::dims::sub(self, rhs) }
}

impl<R: Quantity> Add<R> for Kelvin
where KelvinDim: AddDim<R::Dim>, <KelvinDim as AddDim<R::Dim>>::Output: Dimension,
{
    type Output = AddOutput<Self, R>;
    fn add(self, rhs: R) -> Self::Output { Kelvin::add(self, rhs) }
}

impl<R: Quantity> Sub<R> for Kelvin
where KelvinDim: SubDim<R::Dim>, <KelvinDim as SubDim<R::Dim>>::Output: Dimension,
{
    type Output = SubOutput<Self, R>;
    fn sub(self, rhs: R) -> Self::Output { Kelvin::sub(self, rhs) }
}

impl Kelvin {
    pub const fn mul<Rhs: Quantity>(self, rhs: Rhs) -> MulOutput<Self, Rhs>
    where KelvinDim: MulDim<Rhs::Dim>, <KelvinDim as MulDim<Rhs::Dim>>::Output: Dimension,
    { crate::dims::mul(self, rhs) }
}

impl<R: Quantity> Mul<R> for Kelvin
where KelvinDim: MulDim<R::Dim>, <KelvinDim as MulDim<R::Dim>>::Output: Dimension,
{
    type Output = MulOutput<Self, R>;
    fn mul(self, rhs: R) -> Self::Output { Kelvin::mul(self, rhs) }
}

impl Kelvin {
    pub const fn div<Rhs: Quantity>(self, rhs: Rhs) -> DivOutput<Self, Rhs>
    where KelvinDim: DivDim<Rhs::Dim>, <KelvinDim as DivDim<Rhs::Dim>>::Output: Dimension,
    { crate::dims::div(self, rhs) }
}

impl<R: Quantity> Div<R> for Kelvin
where KelvinDim: DivDim<R::Dim>, <KelvinDim as DivDim<R::Dim>>::Output: Dimension,
{
    type Output = DivOutput<Self, R>;
    fn div(self, rhs: R) -> Self::Output { Kelvin::div(self, rhs) }
}

/// Mean average impls.
impl Kelvin {
    /// Returns the mean of `temps`, or `None` if `temps` is empty.
    pub const fn means(temps: &[Kelvin]) -> Option<Self> {
        if temps.is_empty() { return None; }
        let reference = temps[0].as_kelvin();
        let mut total_change = 0.0_f32;
        let mut i = 1;
        while i < temps.len() {
            total_change += temps[i].as_kelvin() - reference;
            i += 1;
        }
        Some(Self::from_kelvin(reference + total_change / temps.len() as f32))
    }

    /// Computes the mean of `self` with `temp`.
    pub const fn mean(&self, temp: &Kelvin) -> Kelvin {
        Self::from_kelvin(self.as_kelvin().midpoint(temp.as_kelvin()))
    }
}
use super::{
    prefixes::{Prefix, quantity}, prefixes,
};

pub trait MulDim<R> { type Output; }
pub trait DivDim<R> { type Output; }

pub struct ScalarDim; 
pub struct ResistanceDim; 
pub struct CurrentDim; 
pub struct VoltageDim;

/// R * I = V
impl MulDim<CurrentDim> for ResistanceDim { type Output = VoltageDim; }

/// I * R = V
impl MulDim<ResistanceDim> for CurrentDim { type Output = VoltageDim; }

/// V / R = I
impl DivDim<ResistanceDim> for VoltageDim { type Output = CurrentDim; }

/// Some unit * f32 = Some unit
impl<D> MulDim<ScalarDim> for D { type Output = D; }

// Map `Dim` types to their bases.
pub trait Dimension { type Base: quantity::Prefixed<Dim = Self, P = prefixes::Base>; }
// impl Dimension for ResistanceDim { type Base = Ohm; }
// impl Dimension for CurrentDim { type Base = Amp; }
// impl Dimension for VoltageDim { type Base = Volt; }
// impl Dimension for ScalarDim { type Base = f32; }

pub type MulOutput<L, R> = <<<L as quantity::Prefixed>::Dim as MulDim<<R as quantity::Prefixed>::Dim>>::Output as Dimension>::Base;
pub type DivOutput<L, R> = <<<L as quantity::Prefixed>::Dim as DivDim<<R as quantity::Prefixed>::Dim>>::Output as Dimension>::Base;
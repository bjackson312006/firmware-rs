use core::marker::PhantomData;
use core::ops::{Mul, Div, Add, Sub, Rem, Neg};
use crate::dims::{MulDim, DivDim};

mod exa;
pub use exa::*;

mod peta;
pub use peta::*;

mod tera;
pub use tera::*;

mod giga;
pub use giga::*;

mod mega;
pub use mega::*;

mod kilo;
pub use kilo::*;

mod hecto;
pub use hecto::*;

mod deca;
pub use deca::*;

mod base;
pub use base::*;

mod deci;
pub use deci::*;

mod centi;
pub use centi::*;

mod milli;
pub use milli::*;

mod micro;
pub use micro::*;

mod nano;
pub use nano::*;

mod pico;
pub use pico::*;

mod femto;
pub use femto::*;

mod atto;
pub use atto::*;

/// Scalers for SI prefixes.
#[allow(unused)]
pub enum Scaler {
    Exa,
    Peta,
    Tera,
    Giga,
    Mega,
    Kilo,
    Hecto,
    Deca,
    Base,
    Deci,
    Centi,
    Milli,
    Micro,
    Nano,
    Pico,
    Femto,
    Atto
}
impl Scaler {
    pub const fn value(self) -> f32 {
        match self {
            Scaler::Exa => 1e18_f32,
            Scaler::Peta => 1e15_f32,
            Scaler::Tera => 1e12_f32,
            Scaler::Giga => 1e9_f32,
            Scaler::Mega => 1e6_f32,
            Scaler::Kilo => 1e3_f32,
            Scaler::Hecto => 1e2_f32,
            Scaler::Deca => 1e1_f32,
            Scaler::Base => 1e0_f32,
            Scaler::Deci => 1e-1_f32,
            Scaler::Centi => 1e-2_f32,
            Scaler::Milli => 1e-3_f32,
            Scaler::Micro => 1e-6_f32,
            Scaler::Nano => 1e-9_f32,
            Scaler::Pico => 1e-12_f32,
            Scaler::Femto => 1e-15_f32,
            Scaler::Atto => 1e-18_f32,
        }
    }

    pub const fn inverse(self) -> f32 {
        match self {
            Scaler::Exa => 1e-18_f32,
            Scaler::Peta => 1e-15_f32,
            Scaler::Tera => 1e-12_f32,
            Scaler::Giga => 1e-9_f32,
            Scaler::Mega => 1e-6_f32,
            Scaler::Kilo => 1e-3_f32,
            Scaler::Hecto => 1e-2_f32,
            Scaler::Deca => 1e-1_f32,
            Scaler::Base => 1e0_f32,
            Scaler::Deci => 1e1_f32,
            Scaler::Centi => 1e2_f32,
            Scaler::Milli => 1e3_f32,
            Scaler::Micro => 1e6_f32,
            Scaler::Nano => 1e9_f32,
            Scaler::Pico => 1e12_f32,
            Scaler::Femto => 1e15_f32,
            Scaler::Atto => 1e18_f32,
        }
    }
}
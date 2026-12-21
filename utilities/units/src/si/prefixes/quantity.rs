use super::*;
use core::mem::ManuallyDrop;

#[repr(transparent)]
pub struct Quantity<Dim, P> { inner: f32, marker: PhantomData<(Dim, P)> }

pub mod sealed { pub trait Sealed {} }

/// # Safety
/// Implementors must have the same layout as `Quantity<Self::Dim, Self::P>`.
pub unsafe trait Prefixed: sealed::Sealed { type Dim; type P: super::Prefix; }

/// Trait for any type that has a "Base" type.
pub trait HasBase { type Base: Prefixed<Dim = Self, P = super::Base>; }

union Cast<A, B> { a: ManuallyDrop<A>, b: ManuallyDrop<B> }

/// Converts some `T` into its inner `Quantity<T::Dim, T::P>`.
/// 
/// This is a zero-cost helper.
pub const fn unwrap<T: Prefixed>(t: T) -> Quantity<T::Dim, T::P> {
    const { assert!(size_of::<T>() == size_of::<Quantity<T::Dim, T::P>>()) };
    // SAFETY: `Prefixed` guarantees T has the same layout as this Quantity.
    unsafe { ManuallyDrop::into_inner(Cast::<T, Quantity<T::Dim, T::P>> { a: ManuallyDrop::new(t) }.b) }
}

/// Wraps some `Quantity<Dim, P>` into a unique `T`.
/// 
/// This is a zero-cost helper.
pub const fn wrap<T: Prefixed>(q: Quantity<T::Dim, T::P>) -> T {
    const { assert!(size_of::<T>() == size_of::<Quantity<T::Dim, T::P>>()) };
    // SAFETY: `Prefixed` guarantees T has the same layout as this Quantity.
    unsafe { ManuallyDrop::into_inner(Cast::<Quantity<T::Dim, T::P>, T> { a: ManuallyDrop::new(q) }.b) }
}

impl<Dim, P: Prefix> Quantity<Dim, P> {
    pub const fn new(value: f32) -> Self { Self { inner: value, marker: PhantomData } }
    pub const fn as_f32(&self) -> f32 { self.inner }
    pub const fn into_f32(self) -> f32 { self.inner }

    /// Returns this quantity expressed in prefix `Q`.
    pub const fn as_prefix<Q: Prefix>(&self) -> Quantity<Dim, Q> {
        Quantity::new(const {
            /// Table of every possible exponent difference between two prefixes (+/- 18).
            const POW10: [f32; 37] = [
                1e0,  1e1,  1e2,  1e3,  1e4,  1e5,  1e6,  1e7,  1e8,  1e9,
                1e10, 1e11, 1e12, 1e13, 1e14, 1e15, 1e16, 1e17, 1e18, 1e19,
                1e20, 1e21, 1e22, 1e23, 1e24, 1e25, 1e26, 1e27, 1e28, 1e29,
                1e30, 1e31, 1e32, 1e33, 1e34, 1e35, 1e36,
            ];

            #[derive(Clone, Copy)]
            struct Factor { value: f32, divide: bool }
            impl Factor {
                /// Builds `10^exp`.
                const fn pow10(exp: i32) -> Self {
                    Self { value: POW10[exp.unsigned_abs() as usize], divide: exp < 0 }
                }

                const fn apply(self, v: f32) -> f32 {
                    if self.divide { v / self.value } else { v * self.value }
                }
            }


            Factor::pow10(P::EXP - Q::EXP) 
        }.apply(self.inner))
    }

    /// Converts this quantity into prefix `Q`.
    pub const fn into_prefix<Q: Prefix>(self) -> Quantity<Dim, Q> { self.as_prefix() }
}

impl<Dim, P: Prefix> Quantity<Dim, P> {
    pub const fn as_deca(&self) -> Quantity<Dim, super::Deca> { self.as_prefix() }
}
use units::si::prefixes::quantity::Quantity;
use units::si::dims::VoltageDim;
use units::si::voltage::{Volts, Millivolts, Microvolts};
use units::si::prefixes::{Atto, Deci, Deca, Milli, Micro, Centi, Kilo};
use std::println;

pub fn main() {
    let v1 = Quantity::<VoltageDim, Milli>::new(240.0);
    let v2 = Quantity::<VoltageDim, Micro>::new(120.0);
    let v3 = v1.add(v2);
}
use core::marker::PhantomData;
use core::ops::{Mul, Div, Add, Sub, Rem, Neg};

// u_TODO dont make all this stuff pub eventually

pub mod quantity;

pub trait Prefix { const EXP: i32; }

pub struct Exa; impl Prefix for Exa { const EXP: i32 = 18; }
pub struct Peta; impl Prefix for Peta { const EXP: i32 = 15; }
pub struct Tera; impl Prefix for Tera { const EXP: i32 = 12; }
pub struct Giga; impl Prefix for Giga { const EXP: i32 = 9; }
pub struct Mega; impl Prefix for Mega { const EXP: i32 = 6; }
pub struct Kilo; impl Prefix for Kilo { const EXP: i32 = 3; }
pub struct Hecto; impl Prefix for Hecto { const EXP: i32 = 2; }
pub struct Deca; impl Prefix for Deca { const EXP: i32 = 1; }
pub struct Base; impl Prefix for Base { const EXP: i32 = 0; }
pub struct Deci; impl Prefix for Deci { const EXP: i32 = -1; }
pub struct Centi; impl Prefix for Centi { const EXP: i32 = -2; }
pub struct Milli; impl Prefix for Milli { const EXP: i32 = -3; }
pub struct Micro; impl Prefix for Micro { const EXP: i32 = -6; }
pub struct Nano; impl Prefix for Nano { const EXP: i32 = -9; }
pub struct Pico; impl Prefix for Pico { const EXP: i32 = -12; }
pub struct Femto; impl Prefix for Femto { const EXP: i32 = -15; }
pub struct Atto; impl Prefix for Atto { const EXP: i32 = -18; }
use super::*;

pub struct Centi<Dim> { inner: f32, dimension: PhantomData<Dim> }
impl<Dim> Centi<Dim> {
    pub const fn new(value: f32) -> Self { Self { inner: value, dimension: PhantomData } }
}

/// Non-consuming scalers.
impl<Dim> Centi<Dim> {
    pub const fn as_exa(&self) ->   Exa<Dim>   { self.as_base().as_exa() }
    pub const fn as_peta(&self) ->  Peta<Dim>  { self.as_base().as_peta() }
    pub const fn as_tera(&self) ->  Tera<Dim>  { self.as_base().as_tera() }
    pub const fn as_giga(&self) ->  Giga<Dim>  { self.as_base().as_giga() }
    pub const fn as_mega(&self) ->  Mega<Dim>  { self.as_base().as_mega() }
    pub const fn as_kilo(&self) ->  Kilo<Dim>  { self.as_base().as_kilo() }
    pub const fn as_hecto(&self) -> Hecto<Dim> { self.as_base().as_hecto() }
    pub const fn as_deca(&self) ->  Deca<Dim>  { self.as_base().as_deca() }
    pub const fn as_base(&self) ->  Base<Dim>  { Base::from_centi(self.inner) }
    pub const fn as_deci(&self) ->  Deci<Dim>  { self.as_base().as_deci() }
    pub const fn as_f32(&self) ->   f32        { self.inner }
    pub const fn as_milli(&self) -> Milli<Dim> { self.as_base().as_milli() }
    pub const fn as_micro(&self) -> Micro<Dim> { self.as_base().as_micro() }
    pub const fn as_nano(&self) ->  Nano<Dim>  { self.as_base().as_nano() }
    pub const fn as_pico(&self) ->  Pico<Dim>  { self.as_base().as_pico() }
    pub const fn as_femto(&self) -> Femto<Dim> { self.as_base().as_femto() }
    pub const fn as_atto(&self) ->  Atto<Dim>  { self.as_base().as_atto() }
}

/// Consuming scalers.
impl<Dim> Centi<Dim> {
    pub const fn into_exa(self) ->   Exa<Dim>   { self.into_base().into_exa() }
    pub const fn into_peta(self) ->  Peta<Dim>  { self.into_base().into_peta() }
    pub const fn into_tera(self) ->  Tera<Dim>  { self.into_base().into_tera() }
    pub const fn into_giga(self) ->  Giga<Dim>  { self.into_base().into_giga() }
    pub const fn into_mega(self) ->  Mega<Dim>  { self.into_base().into_mega() }
    pub const fn into_kilo(self) ->  Kilo<Dim>  { self.into_base().into_kilo() }
    pub const fn into_hecto(self) -> Hecto<Dim> { self.into_base().into_hecto() }
    pub const fn into_deca(self) ->  Deca<Dim>  { self.into_base().into_deca() }
    pub const fn into_base(self) ->  Base<Dim>  { Base::from_centi(self.inner) }
    pub const fn into_deci(self) ->  Deci<Dim>  { self.into_base().into_deci() }
    pub const fn into_f32(self) ->   f32        { self.inner }
    pub const fn into_milli(self) -> Milli<Dim> { self.into_base().into_milli() }
    pub const fn into_micro(self) -> Micro<Dim> { self.into_base().into_micro() }
    pub const fn into_nano(self) ->  Nano<Dim>  { self.into_base().into_nano() }
    pub const fn into_pico(self) ->  Pico<Dim>  { self.into_base().into_pico() }
    pub const fn into_femto(self) -> Femto<Dim> { self.into_base().into_femto() }
    pub const fn into_atto(self) ->  Atto<Dim>  { self.into_base().into_atto() }
}
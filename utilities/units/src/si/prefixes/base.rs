use super::*;

pub struct Base<Dim> { inner: f32, dimension: PhantomData<Dim> }
impl<Dim> Base<Dim> {
    pub const fn new(value: f32) -> Self { Self::from_base(value) }
}

/// Constructors.
impl<Dim> Base<Dim> {
    pub const fn from_exa(q: f32) ->   Self { Self::from_base(q * const {Scaler::Exa.value()} ) }
    pub const fn from_peta(q: f32) ->  Self { Self::from_base(q * const {Scaler::Peta.value()} ) }
    pub const fn from_tera(q: f32) ->  Self { Self::from_base(q * const {Scaler::Tera.value()} ) }
    pub const fn from_giga(q: f32) ->  Self { Self::from_base(q * const {Scaler::Giga.value()} ) }
    pub const fn from_mega(q: f32) ->  Self { Self::from_base(q * const {Scaler::Mega.value()} ) }
    pub const fn from_kilo(q: f32) ->  Self { Self::from_base(q * const {Scaler::Kilo.value()} ) }
    pub const fn from_hecto(q: f32) -> Self { Self::from_base(q * const {Scaler::Hecto.value()} ) }
    pub const fn from_deca(q: f32) ->  Self { Self::from_base(q * const {Scaler::Deca.value()} ) }
    pub const fn from_base(q: f32) ->  Self { Self { inner: q * const {Scaler::Base.value()}, dimension: PhantomData } }
    pub const fn from_deci(q: f32) ->  Self { Self::from_base(q / const {Scaler::Deci.inverse()} ) }
    pub const fn from_centi(q: f32) -> Self { Self::from_base(q / const {Scaler::Centi.inverse()} ) }
    pub const fn from_milli(q: f32) -> Self { Self::from_base(q / const {Scaler::Milli.inverse()} ) }
    pub const fn from_micro(q: f32) -> Self { Self::from_base(q / const {Scaler::Micro.inverse()} ) }
    pub const fn from_nano(q: f32) ->  Self { Self::from_base(q / const {Scaler::Nano.inverse()} ) }
    pub const fn from_pico(q: f32) ->  Self { Self::from_base(q / const {Scaler::Pico.inverse()} ) }
    pub const fn from_femto(q: f32) -> Self { Self::from_base(q / const {Scaler::Femto.inverse()} ) }
    pub const fn from_atto(q: f32) ->  Self { Self::from_base(q / const {Scaler::Atto.inverse()} ) }
}

/// Non-consuming scalers.
impl<Dim> Base<Dim> {
    pub const fn as_exa(&self) ->   Exa<Dim>   { Exa::new(self.as_f32()   / const {Scaler::Exa.value()}) }
    pub const fn as_peta(&self) ->  Peta<Dim>  { Peta::new(self.as_f32()  / const {Scaler::Peta.value()}) }
    pub const fn as_tera(&self) ->  Tera<Dim>  { Tera::new(self.as_f32()  / const {Scaler::Tera.value()}) }
    pub const fn as_giga(&self) ->  Giga<Dim>  { Giga::new(self.as_f32()  / const {Scaler::Giga.value()}) }
    pub const fn as_mega(&self) ->  Mega<Dim>  { Mega::new(self.as_f32()  / const {Scaler::Mega.value()}) }
    pub const fn as_kilo(&self) ->  Kilo<Dim>  { Kilo::new(self.as_f32()  / const {Scaler::Kilo.value()}) }
    pub const fn as_hecto(&self) -> Hecto<Dim> { Hecto::new(self.as_f32() / const {Scaler::Hecto.value()}) }
    pub const fn as_deca(&self) ->  Deca<Dim>  { Deca::new(self.as_f32()  / const {Scaler::Deca.value()}) }
    pub const fn as_f32(&self) ->   f32        { self.inner }
    pub const fn as_deci(&self) ->  Deci<Dim>  { Deci::new(self.as_f32()  * const {Scaler::Deci.inverse()}) }
    pub const fn as_centi(&self) -> Centi<Dim> { Centi::new(self.as_f32() * const {Scaler::Centi.inverse()}) }
    pub const fn as_milli(&self) -> Milli<Dim> { Milli::new(self.as_f32() * const {Scaler::Milli.inverse()}) }
    pub const fn as_micro(&self) -> Micro<Dim> { Micro::new(self.as_f32() * const {Scaler::Micro.inverse()}) }
    pub const fn as_nano(&self) ->  Nano<Dim>  { Nano::new(self.as_f32()  * const {Scaler::Nano.inverse()}) }
    pub const fn as_pico(&self) ->  Pico<Dim>  { Pico::new(self.as_f32()  * const {Scaler::Pico.inverse()}) }
    pub const fn as_femto(&self) -> Femto<Dim> { Femto::new(self.as_f32() * const {Scaler::Femto.inverse()}) }
    pub const fn as_atto(&self) ->  Atto<Dim>  { Atto::new(self.as_f32()  * const {Scaler::Atto.inverse()}) }
}

/// Consuming scalers.
impl<Dim> Base<Dim> {
    pub const fn into_exa(self) -> Exa<Dim> { Exa::new(self.as_f32()       / const {Scaler::Exa.value()}) }
    pub const fn into_peta(self) -> Peta<Dim> { Peta::new(self.as_f32()    / const {Scaler::Peta.value()}) }
    pub const fn into_tera(self) -> Tera<Dim> { Tera::new(self.as_f32()    / const {Scaler::Tera.value()}) }
    pub const fn into_giga(self) -> Giga<Dim> { Giga::new(self.as_f32()    / const {Scaler::Giga.value()}) }
    pub const fn into_mega(self) -> Mega<Dim> { Mega::new(self.as_f32()    / const {Scaler::Mega.value()}) }
    pub const fn into_kilo(self) -> Kilo<Dim> { Kilo::new(self.as_f32()    / const {Scaler::Kilo.value()}) }
    pub const fn into_hecto(self) -> Hecto<Dim> { Hecto::new(self.as_f32() / const {Scaler::Hecto.value()}) }
    pub const fn into_deca(self) -> Deca<Dim> { Deca::new(self.as_f32()    / const {Scaler::Deca.value()}) }
    pub const fn into_f32(self) -> f32 { self.inner }
    pub const fn into_deci(self) -> Deci<Dim> { Deci::new(self.as_f32()    * const {Scaler::Deci.inverse()}) }
    pub const fn into_centi(self) -> Centi<Dim> { Centi::new(self.as_f32() * const {Scaler::Centi.inverse()}) }
    pub const fn into_milli(self) -> Milli<Dim> { Milli::new(self.as_f32() * const {Scaler::Milli.inverse()}) }
    pub const fn into_micro(self) -> Micro<Dim> { Micro::new(self.as_f32() * const {Scaler::Micro.inverse()}) }
    pub const fn into_nano(self) -> Nano<Dim> { Nano::new(self.as_f32()    * const {Scaler::Nano.inverse()}) }
    pub const fn into_pico(self) -> Pico<Dim> { Pico::new(self.as_f32()    * const {Scaler::Pico.inverse()}) }
    pub const fn into_femto(self) -> Femto<Dim> { Femto::new(self.as_f32() * const {Scaler::Femto.inverse()}) }
    pub const fn into_atto(self) -> Atto<Dim> { Atto::new(self.as_f32()    * const {Scaler::Atto.inverse()}) }
}
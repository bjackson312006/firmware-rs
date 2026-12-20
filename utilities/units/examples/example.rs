use units::{Temperature, TemperatureChange, Resistance, Current, Celsius};
use std::println;

pub fn main() {
    // let c = Temperature::from_celsius(30.0) - Temperature::from_celsius(20.0);
    // let v = Resistance::from_kiloohms(4.5) * Current::from_milliamps(112.54);

    let i = Current::from_milliamps(19.25);
    let r = Resistance::from_kiloohms(4.5);
    
    let v = i * r;


    let t1 = Temperature::from_celsius(30.0);
    let t2 = Temperature::from_celsius(20.0);
    let c = t1 + t2;
    println!("{} degrees C", c.as_celsius());
    
    // let t1 = Temperature::from_celsius(30.0);
    // let t2 = Temperature::from_celsius(20.0);
    // let avg_c = (t1 + t2) / 2.0;
    // println!("{avg_c} degrees C");

    // let t1_celsius = 30.0_f32;
    // let t2_celsius = 20.0_f32;
    // let c = t1_celsius + t2_celsius;
    // println!("{} degrees C", c);


    // let temp = Temperature::from_celsius(30.0) + Temperature::from_celsius(20.0) + Temperature::from_celsius(12.0);
    // let avg = temp / 3.0;
    // println!("{} degrees C", avg.as_celsius());

    // let temp = Celsius::from_celsius(30.0) + Celsius::from_celsius(20.0);
    // println!("{} degrees C", temp.as_celsius());



    let t1 = Celsius::from_celsius(30.0) + Celsius::from_celsius(20.0);
    let t2 = t1.into_kelvin();
    println!("{t2}");

}
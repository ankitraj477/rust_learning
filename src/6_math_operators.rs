fn main() {
    let a: i32 = 10;
    let b: i32 = 20;

    // Max and Min
    println!("Max: {}", a.max(b));
    println!("Min: {}", a.min(b));

    // Absolute Value
    let num: i32 = -15;
    println!("Absolute: {}", num.abs());

    // Square Root
    let number: f64 = 25.0;
    println!("Square Root: {}", number.sqrt());

    // Power
    let power: i32 = 2;
    println!("Power: {}", power.pow(3));

    // Rounding
    let decimal: f64 = 9.75;
    println!("Round: {}", decimal.round());
    println!("Floor: {}", decimal.floor());
    println!("Ceil: {}", decimal.ceil());

    // PI Constant
    // Rust has the number PI (3.14159...) built in. To use it, write use std::f64::consts::PI; at the top of your program.
    let pi = std::f64::consts::PI;
    println!("PI: {}", pi);

    // Circle Area using PI
    let radius: f64 = 5.0;
    let area = pi * radius.powi(2);
    println!("Circle Area: {}", area);
}
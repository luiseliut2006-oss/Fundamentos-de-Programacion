// Problema 24
// Raices reales de ax^2 + bx + c = 0
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let a: f64 = leer("a: ").parse().unwrap();
    let b: f64 = leer("b: ").parse().unwrap();
    let c: f64 = leer("c: ").parse().unwrap();
    let x1;
    let x2;

    let d = b.powi(2) - 4.0 * a * c;

    if a != 0.0 && d >= 0.0 {
        x1 = (-b + d.sqrt()) / (2.0 * a);
        x2 = (-b - d.sqrt()) / (2.0 * a);
    } else {
        x1 = 0.0;
        x2 = 0.0;
    }

    println!();
    println!("x1: {}", x1);
    println!("x2: {}", x2);
}

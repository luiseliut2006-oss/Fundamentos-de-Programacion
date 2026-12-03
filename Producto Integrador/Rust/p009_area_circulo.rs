// Problema 9
// Area de un circulo  A = PI * r^2
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

const PI: f64 = 3.14159;

fn main() {
    let r: f64 = leer("Radio: ").parse().unwrap();

    let a = PI * r.powi(2);

    println!();
    println!("Area: {:.4}", a);
}

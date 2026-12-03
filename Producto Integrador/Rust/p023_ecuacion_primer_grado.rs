// Problema 23
// Resolver ax + b = 0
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
    let x;

    if a != 0.0 {
        x = -b / a;
    } else {
        x = 0.0;
    }

    println!();
    println!("x: {}", x);
}

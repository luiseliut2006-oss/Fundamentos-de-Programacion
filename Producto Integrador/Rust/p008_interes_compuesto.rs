// Problema 8
// Interes compuesto  M = (1 + r%)^t * C ,  I = M - C
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let c: f64 = leer("Capital: ").parse().unwrap();
    let r: f64 = leer("Tasa de interes: ").parse().unwrap();
    let t: f64 = leer("Tiempo: ").parse().unwrap();

    let m = (1.0 + r / 100.0).powf(t) * c;
    let i = m - c;

    println!();
    println!("Interes: {:.2}", i);
    println!("Monto: {:.2}", m);
}

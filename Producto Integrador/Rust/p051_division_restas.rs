// Problema 51
// Cociente y residuo con restas sucesivas.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let mut n: i32 = leer("Numerador: ").parse().unwrap();
    let d: i32 = leer("Denominador: ").parse().unwrap();
    let mut c = 0;

    while n >= d {
        n -= d;
        c += 1;
    }
    let r = n;

    println!();
    println!("Cociente: {}", c);
    println!("Residuo: {}", r);
}

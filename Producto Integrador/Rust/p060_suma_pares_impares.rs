// Problema 60
// Suma de pares e impares de los primeros N.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let n: i32 = leer("Numero: ").parse().unwrap();
    let mut sp = 0;
    let mut si = 0;

    for i in (1..=n).step_by(2) {
        si += i;
    }
    for i in (2..=n).step_by(2) {
        sp += i;
    }

    println!();
    println!("Suma pares: {}", sp);
    println!("Suma impares: {}", si);
}

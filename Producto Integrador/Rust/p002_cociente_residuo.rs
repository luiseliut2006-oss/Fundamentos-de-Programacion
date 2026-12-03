// Problema 2
// Hallar el cociente y el residuo de dos numeros enteros.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let n1: i32 = leer("Numero 1: ").parse().unwrap();
    let n2: i32 = leer("Numero 2: ").parse().unwrap();

    let c = n1 / n2;
    let r = n1 % n2;

    println!();
    println!("Cociente: {}", c);
    println!("Residuo: {}", r);
}

// Problema 11
// El mayor de dos numeros diferentes.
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
    let mut m = 0;

    if n1 > n2 {
        m = n1;
    }
    if n2 > n1 {
        m = n2;
    }

    println!();
    println!("Mayor: {}", m);
}

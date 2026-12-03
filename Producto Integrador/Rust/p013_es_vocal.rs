// Problema 13
// Dado un caracter ver si es vocal.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let c: char = leer("Caracter: ").chars().next().unwrap();

    let mut r = "NO ES VOCAL";
    if c == 'a' || c == 'A' {
        r = "ES VOCAL";
    }
    if c == 'e' || c == 'E' {
        r = "ES VOCAL";
    }
    if c == 'i' || c == 'I' {
        r = "ES VOCAL";
    }
    if c == 'o' || c == 'O' {
        r = "ES VOCAL";
    }
    if c == 'u' || c == 'U' {
        r = "ES VOCAL";
    }

    println!();
    println!("Resultado: {}", r);
}

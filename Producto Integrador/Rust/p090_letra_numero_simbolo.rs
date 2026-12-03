// Problema 90
// Letra, numero o simbolo segun el ASCII.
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
    let r;

    let a = c.to_ascii_uppercase() as u32;

    if a >= 48 && a <= 57 {
        r = "ES NUMERO";
    } else if a >= 65 && a <= 90 {
        r = "ES LETRA";
    } else {
        r = "ES SIMBOLO";
    }

    println!();
    println!("Resultado: {}", r);
}

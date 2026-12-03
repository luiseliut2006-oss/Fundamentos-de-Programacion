// Problema 88
// Codigo ASCII de un caracter.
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

    let a = c as u32;

    println!();
    println!("ASCII: {}", a);
}

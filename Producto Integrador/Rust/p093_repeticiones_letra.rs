// Problema 93
// Cuantas veces aparece una letra en una frase.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let f = leer("Frase: ");
    let l: char = leer("Letra: ").chars().next().unwrap();
    let mut c = 0;

    for ch in f.chars() {
        if ch.to_ascii_uppercase() == l.to_ascii_uppercase() {
            c += 1;
        }
    }

    println!();
    println!("Cantidad: {}", c);
}

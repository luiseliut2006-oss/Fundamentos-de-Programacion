// Problema 89
// Letra vocal (pasandola a mayuscula).
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let mut l: char = leer("Letra: ").chars().next().unwrap();
    l = l.to_ascii_uppercase();
    let r;

    if l == 'A' {
        r = "ES VOCAL";
    } else if l == 'E' {
        r = "ES VOCAL";
    } else if l == 'I' {
        r = "ES VOCAL";
    } else if l == 'O' {
        r = "ES VOCAL";
    } else if l == 'U' {
        r = "ES VOCAL";
    } else {
        r = "NO ES VOCAL";
    }

    println!();
    println!("Respuesta: {}", r);
}

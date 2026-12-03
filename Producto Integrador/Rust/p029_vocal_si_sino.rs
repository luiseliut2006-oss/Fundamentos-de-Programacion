// Problema 29
// Letra vocal con if / else if
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let l: char = leer("Letra: ").chars().next().unwrap();
    let r;

    if l == 'a' || l == 'A' {
        r = "ES VOCAL";
    } else if l == 'e' || l == 'E' {
        r = "ES VOCAL";
    } else if l == 'i' || l == 'I' {
        r = "ES VOCAL";
    } else if l == 'o' || l == 'O' {
        r = "ES VOCAL";
    } else if l == 'u' || l == 'U' {
        r = "ES VOCAL";
    } else {
        r = "NO ES VOCAL";
    }

    println!();
    println!("Resultado: {}", r);
}

// Problema 71
// Suma de 5 numeros en un arreglo.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let mut n = [0; 5];
    let mut s = 0;

    for i in 0..5 {
        n[i] = leer(&format!("Numero {}: ", i + 1)).parse().unwrap();
    }

    for i in 0..=4 {
        s += n[i];
    }

    println!();
    println!("Suma: {}", s);
}

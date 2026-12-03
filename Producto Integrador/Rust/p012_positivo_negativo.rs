// Problema 12
// Positivo, negativo o neutro.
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
    let mut r = "";

    if n > 0 {
        r = "POSITIVO";
    }
    if n < 0 {
        r = "NEGATIVO";
    }
    if n == 0 {
        r = "NEUTRO";
    }

    println!();
    println!("Resultado: {}", r);
}

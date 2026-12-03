// Problema 7
// Suma de los N primeros enteros: n(n+1)/2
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

    let s = (n * (n + 1)) / 2;

    println!();
    println!("Suma: {}", s);
}

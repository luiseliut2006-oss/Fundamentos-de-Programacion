// Problema 4
// Potencia a^n (enteros positivos)
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let a: i32 = leer("a: ").parse().unwrap();
    let n: u32 = leer("n: ").parse().unwrap();

    let p = a.pow(n);

    println!();
    println!("Potencia: {}", p);
}

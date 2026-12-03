// Problema 61
// N^2 = 1 + 3 + 5 + ... + (2N-1)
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
    let mut c = 0;

    for i in 1..=n {
        c = c + (2 * i - 1);
    }

    println!();
    println!("Cuadrado: {}", c);
}

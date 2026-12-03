// Problema 67
// Factorial de un numero.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let n: u64 = leer("Numero: ").parse().unwrap();

    let mut f: u64 = 1;
    for i in 1..=n {
        f *= i;
    }

    println!();
    println!("Factorial: {}", f);
}

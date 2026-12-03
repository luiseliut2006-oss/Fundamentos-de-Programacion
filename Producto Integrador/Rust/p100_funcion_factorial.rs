// Problema 100
// Factorial con una funcion.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn factorial(num: u64) -> u64 {
    let mut f = 1;
    for i in 1..=num {
        f *= i;
    }
    f
}

fn main() {
    let n: u64 = leer("Numero: ").parse().unwrap();

    let f = factorial(n);

    println!();
    println!("Factorial: {}", f);
}

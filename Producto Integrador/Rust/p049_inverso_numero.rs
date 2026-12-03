// Problema 49
// Inverso de un numero.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let mut n: i32 = leer("Numero: ").parse().unwrap();
    let mut i = 0;

    while n > 0 {
        let d = n % 10;
        n = n / 10;
        i = i * 10 + d;
    }

    println!();
    println!("Inverso: {}", i);
}

// Problema 56
// Suma de los primeros N numeros (for)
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
    let mut s = 0;

    for i in 1..=n {
        s = s + i;
    }

    println!();
    println!("Suma: {}", s);
}

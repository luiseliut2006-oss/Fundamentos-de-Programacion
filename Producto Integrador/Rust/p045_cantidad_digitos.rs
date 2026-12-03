// Problema 45
// Cantidad de digitos.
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
    let mut c = 0;

    while n > 0 {
        n = n / 10;
        c += 1;
    }

    println!();
    println!("Cant. Digitos: {}", c);
}

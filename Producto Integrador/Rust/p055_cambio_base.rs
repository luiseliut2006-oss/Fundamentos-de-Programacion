// Problema 55
// Base 10 a otra base menor que 10.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let mut n: i32 = leer("Numero Base 10: ").parse().unwrap();
    let b: i32 = leer("Convertir a base: ").parse().unwrap();
    let mut r = 0;
    let mut p = 1;

    // cada residuo en su lugar: unidades, decenas, centenas...
    while n > 0 {
        let d = n % b;
        n /= b;
        r = r + d * p;
        p = p * 10;
    }

    println!();
    println!("Resultado: {}", r);
}

// Problema 70
// Multiplo de D anterior a N.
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
    let d: i32 = leer("Divisor: ").parse().unwrap();
    let mut r = 0;

    for i in (1..n).rev() {
        if i % d == 0 {
            r = i;
            break;
        }
    }

    println!();
    println!("Respuesta: {}", r);
}

// Problema 5
// Raiz n-esima de a.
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
    let n: i32 = leer("n: ").parse().unwrap();

    // el 0.0000001 es por si powf da 3.99999 en vez de 4
    let r = ((a as f64).powf(1.0 / n as f64) + 0.0000001) as i32;

    println!();
    println!("Radicacion: {}", r);
}

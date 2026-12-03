// Problema 17
// Doble si no es par, si es par el triple.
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
    let r;

    if !(n % 2 == 0) {
        r = n * 2;
    } else {
        r = n * 3;
    }

    println!();
    println!("Resultado: {}", r);
}

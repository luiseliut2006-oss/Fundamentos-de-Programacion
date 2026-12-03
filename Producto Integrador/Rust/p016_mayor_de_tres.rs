// Problema 16
// El mayor de tres numeros.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let n1: i32 = leer("Numero 1: ").parse().unwrap();
    let n2: i32 = leer("Numero 2: ").parse().unwrap();
    let n3: i32 = leer("Numero 3: ").parse().unwrap();
    let m;

    if n1 > n2 {
        if n1 > n3 {
            m = n1;
        } else {
            m = n3;
        }
    } else {
        if n2 > n3 {
            m = n2;
        } else {
            m = n3;
        }
    }

    println!();
    println!("Mayor: {}", m);
}

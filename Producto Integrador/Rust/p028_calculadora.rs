// Problema 28
// Operacion segun el operador; si divide entre 0 da 0.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let op: char = leer("Operacion: ").chars().next().unwrap();
    let n1: i32 = leer("Numero 1: ").parse().unwrap();
    let n2: i32 = leer("Numero 2: ").parse().unwrap();
    let mut r = 0;

    if op == '+' {
        r = n1 + n2;
    } else if op == '-' {
        r = n1 - n2;
    } else if op == '*' {
        r = n1 * n2;
    } else if op == '/' {
        if n2 != 0 {
            r = n1 / n2;
        } else {
            r = 0;
        }
    }

    println!();
    println!("Resultado: {}", r);
}

// Problema 34
// Pago de admision segun colegio (N/P) y nivel (A/B/C)
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let c = leer("Colegio: ").to_uppercase();
    let n = leer("Nivel: ").to_uppercase();
    let mut mp = 0;

    if c == "N" {
        if n == "A" {
            mp = 300;
        } else if n == "B" {
            mp = 200;
        } else if n == "C" {
            mp = 100;
        }
    } else if c == "P" {
        if n == "A" {
            mp = 400;
        } else if n == "B" {
            mp = 300;
        } else if n == "C" {
            mp = 200;
        }
    }

    println!();
    println!("Monto a pagar: {}", mp);
}

// Problema 66
// Multiplos de M en un rango.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let ni: i32 = leer("Num. Inicial: ").parse().unwrap();
    let nf: i32 = leer("Num. Final: ").parse().unwrap();
    let nm: i32 = leer("Num. Multiplo: ").parse().unwrap();
    let mut c = 0;

    for i in ni..=nf {
        if i % nm == 0 {
            c += 1;
        }
    }

    println!();
    println!("Cantidad: {}", c);
}

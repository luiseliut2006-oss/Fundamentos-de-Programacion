// Problema 42
// Cantidad de enteros en un rango.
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
    let mut c = 0;

    let mut i = ni + 1;
    while i < nf {
        c += 1;
        i += 1;
    }

    println!();
    println!("Cantidad: {}", c);
}

// Problema 43
// Cantidad de pares en un rango.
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
    let mut cp = 0;

    let mut i = ni + 1;
    while i < nf {
        if i % 2 == 0 {
            cp += 1;
        }
        i += 1;
    }

    println!();
    println!("Cant. Pares: {}", cp);
}

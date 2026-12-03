// Problema 65
// Positivos y negativos en un rango.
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
    let mut cn = 0;

    for i in ni..=nf {
        if i != 0 {
            if i < 0 {
                cn += 1;
            } else {
                cp += 1;
            }
        }
    }

    println!();
    println!("Cant. Positivo: {}", cp);
    println!("Cant. Negativo: {}", cn);
}

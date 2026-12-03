// Problema 58
// Cantidad de pares en un rango (for)
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let mut ni: i32 = leer("Num. Inicial: ").parse().unwrap();
    let mut nf: i32 = leer("Num. Final: ").parse().unwrap();
    let mut cp = 0;

    ni = ni + 1;
    nf = nf - 1;
    for i in ni..=nf {
        if i % 2 == 0 {
            cp += 1;
        }
    }

    println!();
    println!("Cant. Pares: {}", cp);
}

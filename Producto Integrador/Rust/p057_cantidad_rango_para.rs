// Problema 57
// Cantidad de enteros en un rango (for)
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
    let mut c = 0;

    ni = ni + 1;
    nf = nf - 1;
    for _i in ni..=nf {
        c += 1;
    }

    println!();
    println!("Cantidad: {}", c);
}

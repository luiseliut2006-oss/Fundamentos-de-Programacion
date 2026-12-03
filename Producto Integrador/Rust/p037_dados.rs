// Problema 37
// Premio segun la cantidad de seis en tres dados.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let d1: i32 = leer("Dado 1: ").parse().unwrap();
    let d2: i32 = leer("Dado 2: ").parse().unwrap();
    let d3: i32 = leer("Dado 3: ").parse().unwrap();
    let p;

    if d1 == 6 && d2 == 6 && d3 == 6 {
        p = "ORO";
    } else if (d1 == 6 && d2 == 6) || (d1 == 6 && d3 == 6) || (d2 == 6 && d3 == 6) {
        p = "PLATA";
    } else if d1 == 6 || d2 == 6 || d3 == 6 {
        p = "BRONCE";
    } else {
        p = "PERDIO";
    }

    println!();
    println!("Premio: {}", p);
}

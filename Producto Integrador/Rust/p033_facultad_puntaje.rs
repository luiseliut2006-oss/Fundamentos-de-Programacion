// Problema 33
// Facultad segun el puntaje.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let p: i32 = leer("Puntaje: ").parse().unwrap();
    let f;

    if p >= 70 && p <= 79 {
        f = "ADMINISTRACION";
    } else if p >= 80 && p <= 89 {
        f = "INDUSTRIAL";
    } else if p >= 90 && p <= 99 {
        f = "ELECTRONICA";
    } else if p >= 100 {
        f = "SISTEMAS";
    } else {
        f = "NINGUNA";
    }

    println!();
    println!("Facultad: {}", f);
}

// Problema 87
// Nombre y apellido en mayusculas separados por coma.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let nom = leer("Nombre: ");
    let ape = leer("Apellido: ");

    let nomape = nom.to_uppercase() + ", " + &ape.to_uppercase();

    println!();
    println!("Nombre y Apellido: {}", nomape);
}

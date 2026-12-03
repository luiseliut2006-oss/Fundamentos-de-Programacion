// Problema 86
// Cantidad de caracteres de un nombre.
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

    // chars().count() para que cuente bien la ñ y los acentos
    let can = nom.chars().count();

    println!();
    println!("Cantidad: {}", can);
}

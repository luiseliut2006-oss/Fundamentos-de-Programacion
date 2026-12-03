// Problema 91
// N primeros caracteres de un nombre.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let n = leer("Nombre: ");
    let c: usize = leer("Cantidad: ").parse().unwrap();

    let r: String = n.chars().take(c).collect();

    println!();
    println!("Respuesta: {}", r);
}

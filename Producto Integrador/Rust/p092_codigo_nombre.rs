// Problema 92
// Codigo: primera + tercera + ultima letra + longitud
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
    let letras: Vec<char> = n.chars().collect();

    let p = letras[0];
    let t = letras[2];
    let u = letras[letras.len() - 1];
    let l = letras.len();

    let c = format!("{}{}{}{}", p, t, u, l);

    println!();
    println!("Codigo: {}", c);
}

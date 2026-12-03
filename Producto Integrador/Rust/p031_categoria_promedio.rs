// Problema 31
// Promedio -> categoria
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let p: i32 = leer("Promedio: ").parse().unwrap();
    let mut c = "";

    if p >= 0 && p <= 5 {
        c = "PESIMO";
    } else if p >= 6 && p <= 10 {
        c = "MALO";
    } else if p >= 11 && p <= 14 {
        c = "REGULAR";
    } else if p >= 15 && p <= 17 {
        c = "BUENO";
    } else if p >= 18 && p <= 20 {
        c = "EXCELENTE";
    }

    println!();
    println!("Categoria: {}", c);
}

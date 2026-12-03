// Problema 26
// Numero 1-4 -> estacion
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let n: i32 = leer("Numero: ").parse().unwrap();

    let e = match n {
        1 => "VERANO",
        2 => "OTOÑO",
        3 => "INVIERNO",
        4 => "PRIMAVERA",
        _ => "",
    };

    println!();
    println!("Estacion: {}", e);
}

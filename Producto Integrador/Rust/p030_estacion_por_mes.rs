// Problema 30
// Mes -> estacion
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let m: i32 = leer("Mes: ").parse().unwrap();

    let e = match m {
        1 | 2 | 3 => "VERANO",
        4 | 5 | 6 => "OTOÑO",
        7 | 8 | 9 => "INVIERNO",
        10 | 11 | 12 => "PRIMAVERA",
        _ => "",
    };

    println!();
    println!("Estacion: {}", e);
}

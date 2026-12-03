// Problema 21
// Tipo de clima segun la temperatura.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let t: i32 = leer("Temperatura: ").parse().unwrap();
    let c;

    if t < 10 {
        c = "FRIO";
    } else if t >= 10 && t <= 20 {
        c = "NUBLADO";
    } else if t >= 21 && t <= 30 {
        c = "CALOR";
    } else {
        c = "TROPICAL";
    }

    println!();
    println!("Clima: {}", c);
}

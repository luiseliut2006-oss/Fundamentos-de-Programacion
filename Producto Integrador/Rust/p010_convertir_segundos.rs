// Problema 10
// Segundos a horas, minutos y segundos.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

const HORA: i32 = 3600;
const MINUTO: i32 = 60;

fn main() {
    let mut t: i32 = leer("Tiempo en segundos: ").parse().unwrap();

    let h = t / HORA;
    t = t % HORA;
    let m = t / MINUTO;
    let s = t % MINUTO;

    println!();
    println!("Hora: {}", h);
    println!("Minuto: {}", m);
    println!("Segundo: {}", s);
}

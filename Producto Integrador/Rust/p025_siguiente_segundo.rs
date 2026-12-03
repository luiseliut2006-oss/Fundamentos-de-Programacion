// Problema 25
// Hora del siguiente segundo.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let mut h: i32 = leer("Hora: ").parse().unwrap();
    let mut m: i32 = leer("Minuto: ").parse().unwrap();
    let mut s: i32 = leer("Segundo: ").parse().unwrap();

    s += 1;
    if s == 60 {
        s = 0;
        m += 1;
        if m == 60 {
            m = 0;
            h += 1;
            if h == 24 {
                h = 0;
            }
        }
    }

    println!();
    println!("Hora: {}", h);
    println!("Minuto: {}", m);
    println!("Segundo: {}", s);
}

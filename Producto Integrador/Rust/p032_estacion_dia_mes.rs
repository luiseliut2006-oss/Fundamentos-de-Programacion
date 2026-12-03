// Problema 32
// Dia y mes -> estacion
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let d: i32 = leer("Dia: ").parse().unwrap();
    let m: i32 = leer("Mes: ").parse().unwrap();
    let mut e = "";

    match m {
        1 | 2 | 3 => {
            e = "VERANO";
            if m == 3 && d > 20 {
                e = "OTOÑO";
            }
        }
        4 | 5 | 6 => {
            e = "OTOÑO";
            if m == 6 && d > 21 {
                e = "INVIERNO";
            }
        }
        7 | 8 | 9 => {
            e = "INVIERNO";
            if m == 9 && d > 22 {
                e = "PRIMAVERA";
            }
        }
        10 | 11 | 12 => {
            e = "PRIMAVERA";
            if m == 12 && d > 20 {
                e = "VERANO";
            }
        }
        _ => {}
    }

    println!();
    println!("Estacion: {}", e);
}

// Problema 38
// Validar una fecha (con bisiestos).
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
    let a: i32 = leer("Año: ").parse().unwrap();

    let dmax = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if a % 4 == 0 && (!(a % 100 == 0) || a % 400 == 0) {
                29
            } else {
                28
            }
        }
        _ => 0,
    };

    let r;
    if (d > 0 && d <= dmax) && (m > 0 && m < 13) && a > 0 {
        r = "CORRECTO";
    } else {
        r = "INCORRECTO";
    }

    println!();
    println!("Respuesta: {}", r);
}

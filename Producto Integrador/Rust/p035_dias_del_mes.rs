// Problema 35
// Nombre del mes y cuantos dias tiene.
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
    let a: i32 = leer("Año: ").parse().unwrap();
    let d;
    let ml;

    match m {
        1 => { d = 31; ml = "ENERO"; }
        2 => {
            if a % 4 == 0 && (a % 100 != 0 || a % 400 == 0) {
                d = 29;
            } else {
                d = 28;
            }
            ml = "FEBRERO";
        }
        3 => { d = 31; ml = "MARZO"; }
        4 => { d = 30; ml = "ABRIL"; }
        5 => { d = 31; ml = "MAYO"; }
        6 => { d = 30; ml = "JUNIO"; }
        7 => { d = 31; ml = "JULIO"; }
        8 => { d = 31; ml = "AGOSTO"; }
        9 => { d = 30; ml = "SEPTIEMBRE"; }
        10 => { d = 31; ml = "OCTUBRE"; }
        11 => { d = 30; ml = "NOVIEMBRE"; }
        12 => { d = 31; ml = "DICIEMBRE"; }
        _ => { d = 0; ml = ""; }
    }

    println!();
    println!("Mes: {}", ml);
    println!("Dias: {}", d);
}

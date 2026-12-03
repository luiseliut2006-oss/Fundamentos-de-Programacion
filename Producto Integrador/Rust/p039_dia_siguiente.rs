// Problema 39
// Fecha del dia siguiente.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let mut d: i32 = leer("Dia: ").parse().unwrap();
    let mut m: i32 = leer("Mes: ").parse().unwrap();
    let mut a: i32 = leer("Año: ").parse().unwrap();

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

    d = d + 1;
    if d > dmax {
        d = 1;
        m += 1;
        if m == 13 {
            m = 1;
            a += 1;
        }
    }

    println!();
    println!("Dia: {}", d);
    println!("Mes: {}", m);
    println!("Año: {}", a);
}

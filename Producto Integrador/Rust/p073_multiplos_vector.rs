// Problema 73
// Cuantos de 5 numeros son multiplos del divisor.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let mut n = [0; 5];
    let mut c = 0;

    for i in 0..5 {
        n[i] = leer(&format!("Numero {}: ", i + 1)).parse().unwrap();
    }
    let d: i32 = leer("Divisor: ").parse().unwrap();

    for i in 0..=4 {
        if n[i] % d == 0 {
            c += 1;
        }
    }

    println!();
    println!("Cantidad: {}", c);
}

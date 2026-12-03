// Problema 80
// Pares e impares en una matriz de 3x2.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let mut n = [[0; 2]; 3];
    let mut cp = 0;
    let mut ci = 0;

    for i in 0..3 {
        for j in 0..2 {
            n[i][j] = leer(&format!("Numero ({},{}): ", i, j)).parse().unwrap();
        }
    }

    for i in 0..=2 {
        for j in 0..=1 {
            if n[i][j] % 2 == 0 {
                cp += 1;
            } else {
                ci += 1;
            }
        }
    }

    println!();
    println!("Cant. Pares: {}", cp);
    println!("Cant. Impares: {}", ci);
}

// Problema 79
// Suma de cada columna de una matriz de 4x3.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let mut n = [[0; 3]; 4];
    let mut s0 = 0;
    let mut s1 = 0;
    let mut s2 = 0;

    for i in 0..4 {
        for j in 0..3 {
            n[i][j] = leer(&format!("Numero ({},{}): ", i, j)).parse().unwrap();
        }
    }

    for i in 0..=3 {
        s0 += n[i][0];
        s1 += n[i][1];
        s2 += n[i][2];
    }

    println!();
    println!("Suma Col. 0: {}", s0);
    println!("Suma Col. 1: {}", s1);
    println!("Suma Col. 2: {}", s2);
}

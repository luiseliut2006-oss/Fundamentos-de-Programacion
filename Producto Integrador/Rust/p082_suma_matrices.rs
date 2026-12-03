// Problema 82
// Suma de dos matrices de 2x2.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let mut a = [[0; 2]; 2];
    let mut b = [[0; 2]; 2];
    let mut c = [[0; 2]; 2];

    println!("Arreglo A:");
    println!("===========");
    for i in 0..2 {
        for j in 0..2 {
            a[i][j] = leer(&format!("Numero ({},{}): ", i, j)).parse().unwrap();
        }
    }

    println!();
    println!("Arreglo B:");
    println!("===========");
    for i in 0..2 {
        for j in 0..2 {
            b[i][j] = leer(&format!("Numero ({},{}): ", i, j)).parse().unwrap();
        }
    }

    for i in 0..=1 {
        for j in 0..=1 {
            c[i][j] = a[i][j] + b[i][j];
        }
    }

    println!();
    println!("Arreglo C:");
    println!("===========");
    for i in 0..2 {
        for j in 0..2 {
            println!("Numero ({},{}): {}", i, j, c[i][j]);
        }
    }
}

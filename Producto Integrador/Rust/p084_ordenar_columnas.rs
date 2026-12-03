// Problema 84
// Ordenar cada columna de una matriz de 3x2.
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

    for i in 0..3 {
        for j in 0..2 {
            n[i][j] = leer(&format!("Numero ({},{}): ", i, j)).parse().unwrap();
        }
    }

    let ls = 2;
    for _i in 0..ls {
        for j in 0..ls {
            if n[j][0] > n[j + 1][0] {
                let tmp = n[j][0];
                n[j][0] = n[j + 1][0];
                n[j + 1][0] = tmp;
            }
            if n[j][1] > n[j + 1][1] {
                let tmp = n[j][1];
                n[j][1] = n[j + 1][1];
                n[j + 1][1] = tmp;
            }
        }
    }

    println!();
    println!("Ordenado por columnas");
    for i in 0..3 {
        for j in 0..2 {
            println!("Numero ({},{}): {}", i, j, n[i][j]);
        }
    }
}

// Problema 85
// Ordenar los numeros de una matriz de 3x3.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let mut n = [[0; 3]; 3];
    let mut o = [0; 9];

    for i in 0..3 {
        for j in 0..3 {
            n[i][j] = leer(&format!("Numero ({},{}): ", i, j)).parse().unwrap();
        }
    }

    // matriz -> vector
    let mut x = 0;
    for i in 0..=2 {
        for j in 0..=2 {
            o[x] = n[i][j];
            x += 1;
        }
    }

    // burbuja
    let ls = o.len() - 1;
    for _i in 0..ls {
        for j in 0..ls {
            if o[j] > o[j + 1] {
                let tmp = o[j + 1];
                o[j + 1] = o[j];
                o[j] = tmp;
            }
        }
    }

    // vector -> matriz
    x = 0;
    for i in 0..=2 {
        for j in 0..=2 {
            n[i][j] = o[x];
            x += 1;
        }
    }

    println!();
    println!("Ordenado");
    for i in 0..3 {
        for j in 0..3 {
            println!("Numero ({},{}): {}", i, j, n[i][j]);
        }
    }
}

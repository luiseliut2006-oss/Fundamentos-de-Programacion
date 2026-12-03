// Problema 77
// Ordenar 4 numeros con burbuja.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let mut n = [0; 4];

    for i in 0..4 {
        n[i] = leer(&format!("Numero {}: ", i + 1)).parse().unwrap();
    }

    let li = 0;
    let ls = n.len() - 1;
    for _i in li..ls {
        for j in li..ls {
            if n[j] > n[j + 1] {
                let tmp = n[j];
                n[j] = n[j + 1];
                n[j + 1] = tmp;
            }
        }
    }

    println!();
    println!("Ordenado");
    for i in 0..4 {
        println!("Numero {}: {}", i + 1, n[i]);
    }
}

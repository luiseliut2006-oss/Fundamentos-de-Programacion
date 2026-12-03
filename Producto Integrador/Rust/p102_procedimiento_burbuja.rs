// Problema 102
// Burbuja con un procedimiento (el arreglo se pasa con &mut).
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn ordenar(n: &mut [i32; 4]) {
    let li = 0;
    let ls = 3;
    for _i in li..ls {
        for j in li..ls {
            if n[j] > n[j + 1] {
                let tmp = n[j];
                n[j] = n[j + 1];
                n[j + 1] = tmp;
            }
        }
    }
}

fn main() {
    let mut n = [0; 4];

    for i in 0..4 {
        n[i] = leer(&format!("Numero {}: ", i + 1)).parse().unwrap();
    }

    ordenar(&mut n);

    println!();
    println!("Ordenado");
    for i in 0..4 {
        println!("Numero {}: {}", i + 1, n[i]);
    }
}

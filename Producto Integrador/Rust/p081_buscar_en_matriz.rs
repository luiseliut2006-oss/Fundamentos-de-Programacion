// Problema 81
// Buscar un numero en una matriz de 4x3.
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

    for i in 0..4 {
        for j in 0..3 {
            n[i][j] = leer(&format!("Numero ({},{}): ", i, j)).parse().unwrap();
        }
    }
    let nb: i32 = leer("Numero a buscar: ").parse().unwrap();

    let mut r = "NO EXISTE";
    let mut p1: i32 = -1;
    let mut p2: i32 = -1;
    for i in 0..=3 {
        for j in 0..=2 {
            if n[i][j] == nb {
                r = "SI EXISTE";
                p1 = i as i32;
                p2 = j as i32;
                break;
            }
        }
        if r == "SI EXISTE" {
            break;
        }
    }

    println!();
    println!("Respuesta: {}", r);
    println!("Posicion 1era Dim.: {}", p1);
    println!("Posicion 2da Dim.: {}", p2);
}

// Problema 75
// Busqueda secuencial en 7 numeros.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let mut n = [0; 7];

    for i in 0..7 {
        n[i] = leer(&format!("Numero {}: ", i + 1)).parse().unwrap();
    }
    let nb: i32 = leer("Numero a buscar: ").parse().unwrap();

    let mut r = "NO EXISTE";
    let mut p: i32 = -1;
    for i in 0..=6 {
        if n[i] == nb {
            r = "EXISTE";
            p = i as i32;
            break;
        }
    }

    println!();
    println!("Respuesta: {}", r);
    println!("Posicion: {}", p);
}

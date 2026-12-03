// Problema 76
// Cuantos numeros de A estan en B.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let mut a = [0; 4];
    let mut b = [0; 4];
    let mut c = 0;

    println!("Arreglo A");
    println!("==========");
    for i in 0..4 {
        a[i] = leer(&format!("Numero {}: ", i + 1)).parse().unwrap();
    }

    println!();
    println!("Arreglo B");
    println!("==========");
    for i in 0..4 {
        b[i] = leer(&format!("Numero {}: ", i + 1)).parse().unwrap();
    }

    for i in 0..=3 {
        for j in 0..=3 {
            if a[i] == b[j] {
                c += 1;
            }
        }
    }

    println!();
    println!("Cantidad: {}", c);
}

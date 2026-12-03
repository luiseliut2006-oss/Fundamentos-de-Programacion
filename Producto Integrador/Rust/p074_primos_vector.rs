// Problema 74
// Cuantos primos hay en 5 numeros.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let mut n = [0; 5];
    let mut c = 0;

    for i in 0..5 {
        n[i] = leer(&format!("Numero {}: ", i + 1)).parse().unwrap();
    }

    for i in 0..=4 {
        let mut flag = true;
        for j in 2..=n[i] / 2 {
            if n[i] % j == 0 {
                flag = false;
                break;
            }
        }
        if flag {
            c += 1;
        }
    }

    println!();
    println!("Cantidad: {}", c);
}

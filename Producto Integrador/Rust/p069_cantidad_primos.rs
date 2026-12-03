// Problema 69
// Cantidad de primos en los primeros N numeros.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let n: i32 = leer("Numero: ").parse().unwrap();
    let mut c = 0;

    for i in 2..=n {
        let mut flag = true;
        for j in 2..=i / 2 {
            if i % j == 0 {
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

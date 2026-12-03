// Problema 47
// Digito mayor de un numero.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let mut n: i32 = leer("Numero: ").parse().unwrap();
    let mut m = 0;

    while n > 0 {
        let d = n % 10;
        if d > m {
            m = d;
        }
        n /= 10;
    }

    println!();
    println!("Digito mayor: {}", m);
}

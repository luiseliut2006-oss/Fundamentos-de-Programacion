// Problema 46
// Cantidad de digitos pares.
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
    let mut c = 0;

    while n > 0 {
        let d = n % 10;
        if d % 2 == 0 {
            c += 1;
        }
        n /= 10;
    }

    println!();
    println!("Cant. Digitos pares: {}", c);
}

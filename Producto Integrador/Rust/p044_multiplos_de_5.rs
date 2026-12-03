// Problema 44
// Multiplos de 5 en los primeros N numeros.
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

    let mut i = 1;
    while i <= n {
        if i % 5 == 0 {
            c += 1;
        }
        i += 1;
    }

    println!();
    println!("Cantidad: {}", c);
}

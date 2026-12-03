// Problema 64
// Serie 1/2 + 2/3 + 3/4 + ... hasta N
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
    let mut s = 0.0;

    for i in 1..n {
        let x = i as f64;
        s = s + (x / (x + 1.0));
    }

    println!();
    println!("Suma: {:.4}", s);
}

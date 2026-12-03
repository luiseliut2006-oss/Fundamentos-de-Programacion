// Problema 52
// Numero capicua.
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
    let mut i = 0;

    let mut t = n;
    while t > 0 {
        let d = t % 10;
        t = t / 10;
        i = i * 10 + d;
    }

    let r = if n == i { "ES CAPICUA" } else { "NO ES CAPICUA" };

    println!();
    println!("Resultado: {}", r);
}

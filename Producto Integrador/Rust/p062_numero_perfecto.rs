// Problema 62
// Numero perfecto.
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
    let mut s = 0;

    for i in 1..=n / 2 {
        if n % i == 0 {
            s += i;
        }
    }

    let r = if n == s { "PERFECTO" } else { "NO ES PERFECTO" };

    println!();
    println!("Resultado: {}", r);
}

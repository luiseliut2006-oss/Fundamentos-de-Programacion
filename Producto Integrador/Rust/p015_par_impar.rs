// Problema 15
// Par o impar.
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

    let r = if n % 2 == 0 { "PAR" } else { "IMPAR" };

    println!();
    println!("Resultado: {}", r);
}

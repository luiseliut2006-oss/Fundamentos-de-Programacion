// Problema 14
// Multiplo de 3 y 5.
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
    let r;

    if n % 3 == 0 && n % 5 == 0 {
        r = "SI ES MULTIPLO DE 3 Y 5";
    } else {
        r = "NO ES MULTIPLO DE 3 Y 5";
    }

    println!();
    println!("Resultado: {}", r);
}

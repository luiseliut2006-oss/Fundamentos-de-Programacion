// Problema 41
// Suma de los primeros N numeros (while)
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

    let mut i = 1;
    while i <= n {
        s = s + i;
        i = i + 1;
    }

    println!();
    println!("Suma: {}", s);
}

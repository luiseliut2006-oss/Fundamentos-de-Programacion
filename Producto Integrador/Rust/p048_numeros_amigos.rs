// Problema 48
// Numeros amigos (while)
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let n1: i32 = leer("Numero 1: ").parse().unwrap();
    let n2: i32 = leer("Numero 2: ").parse().unwrap();
    let mut s1 = 0;
    let mut s2 = 0;

    let mut i = 1;
    while i <= n1 / 2 {
        if n1 % i == 0 {
            s1 += i;
        }
        i += 1;
    }

    i = 1;
    while i <= n2 / 2 {
        if n2 % i == 0 {
            s2 += i;
        }
        i += 1;
    }

    let r = if n1 == s2 && n2 == s1 { "SON AMIGOS" } else { "NO SON AMIGOS" };

    println!();
    println!("Resultado: {}", r);
}

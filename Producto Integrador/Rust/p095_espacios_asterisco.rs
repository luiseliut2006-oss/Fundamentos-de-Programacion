// Problema 95
// Cambiar los espacios por *
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let f1 = leer("Frase: ");
    let mut f2 = String::new();

    for ch in f1.chars() {
        let mut c = ch;
        if c == ' ' {
            c = '*';
        }
        f2.push(c);
    }

    println!();
    println!("Frase encriptada: {}", f2);
}

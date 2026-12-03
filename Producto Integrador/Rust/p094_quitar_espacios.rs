// Problema 94
// Frase sin espacios (cortando en cada espacio como en el libro).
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

    let mut p = 0;
    for (i, ch) in f1.char_indices() {
        if ch == ' ' {
            let t = &f1[p..i];
            p = i + 1;
            f2.push_str(t);
        }
    }
    let t = &f1[p..];
    f2.push_str(t);

    println!();
    println!("Frase sin espacios: {}", f2);
}

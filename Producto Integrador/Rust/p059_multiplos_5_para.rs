// Problema 59
// Multiplos de 5 (for de 5 en 5)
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

    for _i in (5..=n).step_by(5) {
        c += 1;
    }

    println!();
    println!("Cantidad: {}", c);
}

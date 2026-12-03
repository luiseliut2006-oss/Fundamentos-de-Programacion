// Problema 68
// Numero primo (for)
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

    let mut flag = true;
    for i in 2..=n / 2 {
        if n % i == 0 {
            flag = false;
            break;
        }
    }

    let r = if flag { "ES PRIMO" } else { "NO ES PRIMO" };

    println!();
    println!("Respuesta: {}", r);
}

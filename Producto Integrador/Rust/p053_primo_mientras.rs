// Problema 53
// Numero primo (while)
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
    let mut i = 2;
    while i <= n / 2 {
        if n % i == 0 {
            flag = false;
            break;
        }
        i += 1;
    }

    let r = if flag { "ES PRIMO" } else { "NO ES PRIMO" };

    println!();
    println!("Respuesta: {}", r);
}

// Problema 54
// Ver si un numero pertenece a una base.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let mut n: i32 = leer("Numero: ").parse().unwrap();
    let b: i32 = leer("Base: ").parse().unwrap();

    let mut flag = true;
    while n > 0 {
        let d = n % 10;
        n /= 10;
        if d >= b {
            flag = false;
            break;
        }
    }

    let r = if flag { "BASE CORRECTA" } else { "BASE INCORRECTA" };

    println!();
    println!("Resultado: {}", r);
}

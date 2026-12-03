// Problema 50
// Cubo perfecto (armstrong), ej. 153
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

    let mut t = n;
    while t > 0 {
        let d = t % 10;
        t /= 10;
        s = s + d.pow(3);
    }

    let r = if n == s { "CUBO PERFECTO" } else { "NO ES CUBO PERFECTO" };

    println!();
    println!("Resultado: {}", r);
}

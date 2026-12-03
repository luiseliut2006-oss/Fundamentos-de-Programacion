// Problema 6
// Numero de 5 digitos en orden inverso (sin ciclos, como en el libro).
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
    let mut r: i32;
    let mut ni: i32;

    r = n % 10;
    n = n / 10;
    ni = r * 10;

    r = n % 10;
    n = n / 10;
    ni = (ni + r) * 10;

    r = n % 10;
    n = n / 10;
    ni = (ni + r) * 10;

    r = n % 10;
    n = n / 10;
    ni = (ni + r) * 10;

    ni = ni + n;

    println!();
    println!("Inverso: {}", ni);
}

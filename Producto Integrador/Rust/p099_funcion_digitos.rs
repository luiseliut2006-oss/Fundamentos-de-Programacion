// Problema 99
// Cantidad de digitos con una funcion.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn cantidad_digitos(mut num: i32) -> i32 {
    let mut c = 0;
    while num > 0 {
        num = num / 10;
        c += 1;
    }
    c
}

fn main() {
    let n: i32 = leer("Numero: ").parse().unwrap();

    let c = cantidad_digitos(n);

    println!();
    println!("Cant. Digitos: {}", c);
}

// Problema 96
// Suma con una funcion.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn sumar(num1: i32, num2: i32) -> i32 {
    let s = num1 + num2;
    s
}

fn main() {
    let n1: i32 = leer("Numero 1: ").parse().unwrap();
    let n2: i32 = leer("Numero 2: ").parse().unwrap();

    let s = sumar(n1, n2);

    println!();
    println!("Suma: {}", s);
}

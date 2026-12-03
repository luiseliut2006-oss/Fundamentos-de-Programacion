// Problema 101
// Suma de un arreglo con una funcion.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn sumar(num: &[i32; 5]) -> i32 {
    let mut s = 0;
    for i in 0..=4 {
        s += num[i];
    }
    s
}

fn main() {
    let mut n = [0; 5];

    for i in 0..5 {
        n[i] = leer(&format!("Numero {}: ", i + 1)).parse().unwrap();
    }

    let s = sumar(&n);

    println!();
    println!("Suma: {}", s);
}

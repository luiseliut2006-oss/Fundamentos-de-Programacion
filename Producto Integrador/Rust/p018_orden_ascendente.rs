// Problema 18
// Tres numeros en orden ascendente.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let n1: i32 = leer("Numero 1: ").parse().unwrap();
    let n2: i32 = leer("Numero 2: ").parse().unwrap();
    let n3: i32 = leer("Numero 3: ").parse().unwrap();

    let mayor;
    if n1 > n2 && n1 > n3 {
        mayor = n1;
    } else if n2 > n1 && n2 > n3 {
        mayor = n2;
    } else {
        mayor = n3;
    }

    let menor;
    if n1 < n2 && n1 < n3 {
        menor = n1;
    } else if n2 < n1 && n2 < n3 {
        menor = n2;
    } else {
        menor = n3;
    }

    let inter = (n1 + n2 + n3) - (mayor + menor);

    println!();
    println!("Mayor: {}", mayor);
    println!("Intermedio: {}", inter);
    println!("Menor: {}", menor);
}

// Problema 36
// Precio segun calidad y producto.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let c: i32 = leer("Calidad: ").parse().unwrap();
    let p: i32 = leer("Producto: ").parse().unwrap();

    let precio = match c {
        1 => match p {
            1 => 5000,
            2 => 4500,
            3 => 4000,
            _ => 0,
        },
        2 => match p {
            1 => 4500,
            2 => 4000,
            3 => 3500,
            _ => 0,
        },
        3 => match p {
            1 => 4000,
            2 => 3500,
            3 => 3000,
            _ => 0,
        },
        _ => 0,
    };

    println!();
    println!("Precio: {}", precio);
}

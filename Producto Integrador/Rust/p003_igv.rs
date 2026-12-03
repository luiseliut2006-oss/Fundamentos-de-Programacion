// Problema 3
// Dado el valor de venta, hallar el IGV (19%) y el precio de venta.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn main() {
    let vv: f64 = leer("Valor de venta: ").parse().unwrap();

    let igv = vv * 0.19;
    let pv = vv + igv;

    println!();
    println!("IGV: {:.2}", igv);
    println!("Precio de venta: {:.2}", pv);
}

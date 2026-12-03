// Problema 20
// Descuento por escala (10%, 20%, 30%) mas IGV.
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

const D1: f64 = 0.1;
const D2: f64 = 0.2;
const D3: f64 = 0.3;
const IGV: f64 = 0.19;

fn main() {
    let c: f64 = leer("Consumo: ").parse().unwrap();
    let m_d;

    if c > 200.0 {
        m_d = c * D3;
    } else if c > 100.0 {
        m_d = c * D2;
    } else {
        m_d = c * D1;
    }

    let m_igv = (c - m_d) * IGV;
    let p = c - m_d + m_igv;

    println!();
    println!("Monto descuento: {:.2}", m_d);
    println!("Impuesto IGV: {:.2}", m_igv);
    println!("Importe a pagar: {:.2}", p);
}

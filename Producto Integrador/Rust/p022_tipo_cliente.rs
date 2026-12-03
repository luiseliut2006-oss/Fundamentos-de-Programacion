// Problema 22
// Descuento o recargo segun tipo de cliente (G/A) y forma de pago (C/P).
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

const DESC_G: f64 = 0.15;
const DESC_A: f64 = 0.2;
const REC_G: f64 = 0.1;
const REC_A: f64 = 0.05;

fn main() {
    let mc: f64 = leer("Monto de compra: ").parse().unwrap();
    let tc = leer("Tipo de cliente: ").to_uppercase();
    let fp = leer("Forma de pago: ").to_uppercase();
    let m;
    let tp;
    let r;

    if tc == "G" {
        if fp == "C" {
            m = mc * DESC_G;
            tp = mc - m;
            r = "DESCUENTO 15%";
        } else {
            m = mc * REC_G;
            tp = mc + m;
            r = "RECARGO 10%";
        }
    } else {
        if fp == "C" {
            m = mc * DESC_A;
            tp = mc - m;
            r = "DESCUENTO 20%";
        } else {
            m = mc * REC_A;
            tp = mc + m;
            r = "RECARGO 5%";
        }
    }

    println!();
    println!("{}: {}", r, m);
    println!("Total a pagar: {}", tp);
}

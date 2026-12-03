// Problema 40
// Numeros romanos menores a 4000.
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
    let mut r = String::new();

    if n <= 3999 {
        let u = n % 10;
        n = n / 10;
        let d = n % 10;
        n = n / 10;
        let c = n % 10;
        n = n / 10;
        let m = n % 10;

        match m {
            1 => r.push_str("M"),
            2 => r.push_str("MM"),
            3 => r.push_str("MMM"),
            _ => {}
        }
        match c {
            1 => r.push_str("C"),
            2 => r.push_str("CC"),
            3 => r.push_str("CCC"),
            4 => r.push_str("CD"),
            5 => r.push_str("D"),
            6 => r.push_str("DC"),
            7 => r.push_str("DCC"),
            8 => r.push_str("DCCC"),
            9 => r.push_str("CM"),
            _ => {}
        }
        match d {
            1 => r.push_str("X"),
            2 => r.push_str("XX"),
            3 => r.push_str("XXX"),
            4 => r.push_str("XL"),
            5 => r.push_str("L"),
            6 => r.push_str("LX"),
            7 => r.push_str("LXX"),
            8 => r.push_str("LXXX"),
            9 => r.push_str("XC"),
            _ => {}
        }
        match u {
            1 => r.push_str("I"),
            2 => r.push_str("II"),
            3 => r.push_str("III"),
            4 => r.push_str("IV"),
            5 => r.push_str("V"),
            6 => r.push_str("VI"),
            7 => r.push_str("VII"),
            8 => r.push_str("VIII"),
            9 => r.push_str("IX"),
            _ => {}
        }
    }

    println!();
    println!("Romano: {}", r);
}

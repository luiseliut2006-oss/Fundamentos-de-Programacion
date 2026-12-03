// Problema 98
// Par o impar con un procedimiento (parametro por referencia con &mut).
use std::io::{self, Write};

fn leer(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn par_impar(num: i32, res: &mut String) {
    let r;
    if num % 2 == 0 {
        r = "PAR";
    } else {
        r = "IMPAR";
    }
    *res = r.to_string();
}

fn main() {
    let n: i32 = leer("Numero: ").parse().unwrap();
    let mut r = String::new();

    par_impar(n, &mut r);

    println!();
    println!("Resultado: {}", r);
}

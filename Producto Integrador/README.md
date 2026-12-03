# Producto Integrador

Los 102 problemas del libro *Fundamentos de programación C++ - Más de 100 algoritmos codificados*,
resueltos en cinco lenguajes. Cada problema tiene el mismo número en todas las carpetas
(001 = Problema 1, 002 = Problema 2, ...).

| Carpeta   | Archivos |
|-----------|----------|
| `CSharp/` | `P001Suma.cs` ... `P102ProcedimientoBurbuja.cs` |
| `Java/`   | `P001Suma.java` ... `P102ProcedimientoBurbuja.java` |
| `Pseint/` | `p001_suma.psc` ... `p102_procedimiento_burbuja.psc` |
| `Python/` | `p001_suma.py` ... `p102_procedimiento_burbuja.py` |
| `Rust/`   | `p001_suma.rs` ... `p102_procedimiento_burbuja.rs` |

## Temas

- 1 al 10: estructura secuencial
- 11 al 25: selectiva simple y doble
- 26 al 40: selectiva múltiple
- 41 al 55: repetitiva "mientras"
- 56 al 70: repetitiva "para"
- 71 al 85: arreglos (vectores y matrices)
- 86 al 95: cadenas de caracteres
- 96 al 102: subalgoritmos (funciones y procedimientos)

## Corridas

Dentro de cada carpeta de lenguaje hay una carpeta `corridas/` con la salida de cada programa
corriendo con datos de prueba (un `.txt` por problema).

## Cómo correrlos

- Python: `python Python/p001_suma.py`
- Java (desde Java 11 se puede correr el .java directo): `java Java/P001Suma.java`
- C# (con .NET 10, o pegando la clase en un proyecto de consola): `dotnet run CSharp/P001Suma.cs`
- Rust: `rustc Rust/p001_suma.rs -o p001.exe` y luego `p001.exe`
- PSeInt: abrir el `.psc` en PSeInt y darle Ejecutar (F9)

## Notas

- En PSeInt los arreglos empiezan en 1 (en los demás lenguajes en 0), por eso ahí las posiciones
  salen +1. PSeInt tampoco tiene `break`, entonces donde se sale del ciclo uso `Mientras` con una bandera.
- El 24 (ecuación de segundo grado) lo dejé con `(2 * a)` entre paréntesis, porque en el libro
  viene `/ 2 * a` y así da mal las raíces cuando `a` no es 1.
- El 37 (dados): en el libro la condición de PLATA tiene un `&&` que debería ser `||`; ya está corregido.
- El 33: el libro dice "CIENCIAS" en el código pero en la tabla es Administración, puse ADMINISTRACION.
- El 59: en el libro el for empieza en 1 de 5 en 5 y cuenta de más; lo puse a empezar en 5.
- El 55 (cambio de base): no volteo los residuos al final porque así se pierden los ceros
  (10 en base 2 daba 101). Cada residuo se multiplica por su posición (1, 10, 100...) y ya da 1010.

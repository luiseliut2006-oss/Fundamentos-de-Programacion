// Problema 55
// Dado un numero en base 10, convertirlo a otra base menor que 10.
Algoritmo CambioBase
	Definir n, b, d, p, r Como Entero
	r <- 0
	p <- 1

	Escribir Sin Saltar "Numero Base 10: "
	Leer n
	Escribir Sin Saltar "Convertir a base: "
	Leer b

	// cada residuo lo pongo en su lugar (unidades, decenas, centenas...)
	// asi no se pierden los ceros: 10 en base 2 = 1010
	Mientras n > 0 Hacer
		d <- n MOD b
		n <- trunc(n / b)
		r <- r + d * p
		p <- p * 10
	FinMientras

	Escribir ""
	Escribir "Resultado: ", r
FinAlgoritmo

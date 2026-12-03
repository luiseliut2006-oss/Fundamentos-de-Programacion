// Problema 46
// Dado un numero, determinar la cantidad de digitos pares que contiene.
Algoritmo DigitosPares
	Definir d, c, n Como Entero
	c <- 0

	Escribir Sin Saltar "Numero: "
	Leer n

	Mientras n > 0 Hacer
		d <- n MOD 10
		Si d MOD 2 = 0 Entonces
			c <- c + 1
		FinSi
		n <- trunc(n / 10)
	FinMientras

	Escribir ""
	Escribir "Cant. Digitos pares: ", c
FinAlgoritmo

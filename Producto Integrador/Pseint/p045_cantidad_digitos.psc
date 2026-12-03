// Problema 45
// Dado un numero, determinar cuantos digitos tiene.
Algoritmo CantidadDigitos
	Definir n, c Como Entero
	c <- 0

	Escribir Sin Saltar "Numero: "
	Leer n

	Mientras n > 0 Hacer
		n <- trunc(n / 10)
		c <- c + 1
	FinMientras

	Escribir ""
	Escribir "Cant. Digitos: ", c
FinAlgoritmo

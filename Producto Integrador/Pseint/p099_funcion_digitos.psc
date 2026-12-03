// Problema 99
// Dado un numero, determinar cuantos digitos tiene usando una funcion.

Funcion c <- CantidadDigitos(num)
	Definir c Como Entero
	c <- 0
	Mientras num > 0 Hacer
		num <- trunc(num / 10)
		c <- c + 1
	FinMientras
FinFuncion

Algoritmo FuncionDigitos
	Definir n, c Como Entero

	Escribir Sin Saltar "Numero: "
	Leer n

	c <- CantidadDigitos(n)

	Escribir ""
	Escribir "Cant. Digitos: ", c
FinAlgoritmo

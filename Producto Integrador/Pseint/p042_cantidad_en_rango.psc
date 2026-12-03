// Problema 42
// Dado un rango de numeros enteros, obtener la cantidad de enteros que contiene.
Algoritmo CantidadEnRango
	Definir i, ni, nf, c Como Entero
	c <- 0

	Escribir Sin Saltar "Num. Inicial: "
	Leer ni
	Escribir Sin Saltar "Num. Final: "
	Leer nf

	i <- ni + 1
	Mientras i < nf Hacer
		c <- c + 1
		i <- i + 1
	FinMientras

	Escribir ""
	Escribir "Cantidad: ", c
FinAlgoritmo

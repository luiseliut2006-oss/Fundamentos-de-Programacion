// Problema 57
// Cantidad de enteros que contiene un rango (con Para).
Algoritmo CantidadRangoPara
	Definir i, ni, nf, c Como Entero
	c <- 0

	Escribir Sin Saltar "Num. Inicial: "
	Leer ni
	Escribir Sin Saltar "Num. Final: "
	Leer nf

	ni <- ni + 1
	nf <- nf - 1
	Para i <- ni Hasta nf Con Paso 1 Hacer
		c <- c + 1
	FinPara

	Escribir ""
	Escribir "Cantidad: ", c
FinAlgoritmo

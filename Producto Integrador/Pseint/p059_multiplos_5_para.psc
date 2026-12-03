// Problema 59
// Cantidad de multiplos de 5 en los primeros N numeros (de 5 en 5).
Algoritmo Multiplos5Para
	Definir i, n, c Como Entero
	c <- 0

	Escribir Sin Saltar "Numero: "
	Leer n

	Para i <- 5 Hasta n Con Paso 5 Hacer
		c <- c + 1
	FinPara

	Escribir ""
	Escribir "Cantidad: ", c
FinAlgoritmo

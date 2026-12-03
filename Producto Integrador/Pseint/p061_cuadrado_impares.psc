// Problema 61
// Cuadrado de un numero con N^2 = 1 + 3 + 5 + ... + (2N - 1)
Algoritmo CuadradoImpares
	Definir i, n, c Como Entero
	c <- 0

	Escribir Sin Saltar "Numero: "
	Leer n

	Para i <- 1 Hasta n Con Paso 1 Hacer
		c <- c + (2 * i - 1)
	FinPara

	Escribir ""
	Escribir "Cuadrado: ", c
FinAlgoritmo

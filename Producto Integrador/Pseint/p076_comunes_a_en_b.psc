// Problema 76
// 4 numeros en el vector A y 4 en el vector B, cuantos de A estan en B.
Algoritmo ComunesAenB
	Definir c, i, j Como Entero
	Definir a, b Como Entero
	Dimension a[4], b[4]
	c <- 0

	Escribir "Arreglo A"
	Escribir "=========="
	Para i <- 1 Hasta 4 Con Paso 1 Hacer
		Escribir Sin Saltar "Numero ", i, ": "
		Leer a[i]
	FinPara

	Escribir ""
	Escribir "Arreglo B"
	Escribir "=========="
	Para i <- 1 Hasta 4 Con Paso 1 Hacer
		Escribir Sin Saltar "Numero ", i, ": "
		Leer b[i]
	FinPara

	Para i <- 1 Hasta 4 Con Paso 1 Hacer
		Para j <- 1 Hasta 4 Con Paso 1 Hacer
			Si a[i] = b[j] Entonces
				c <- c + 1
			FinSi
		FinPara
	FinPara

	Escribir ""
	Escribir "Cantidad: ", c
FinAlgoritmo

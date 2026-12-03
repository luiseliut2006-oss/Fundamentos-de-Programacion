// Problema 82
// Dada la matriz A de 2x2 y la matriz B de 2x2, obtener la suma.
Algoritmo SumaMatrices
	Definir i, j Como Entero
	Definir a, b, c Como Entero
	Dimension a[2, 2], b[2, 2], c[2, 2]

	Escribir "Arreglo A:"
	Escribir "==========="
	Para i <- 1 Hasta 2 Con Paso 1 Hacer
		Para j <- 1 Hasta 2 Con Paso 1 Hacer
			Escribir Sin Saltar "Numero (", i, ",", j, "): "
			Leer a[i, j]
		FinPara
	FinPara

	Escribir ""
	Escribir "Arreglo B:"
	Escribir "==========="
	Para i <- 1 Hasta 2 Con Paso 1 Hacer
		Para j <- 1 Hasta 2 Con Paso 1 Hacer
			Escribir Sin Saltar "Numero (", i, ",", j, "): "
			Leer b[i, j]
		FinPara
	FinPara

	Para i <- 1 Hasta 2 Con Paso 1 Hacer
		Para j <- 1 Hasta 2 Con Paso 1 Hacer
			c[i, j] <- a[i, j] + b[i, j]
		FinPara
	FinPara

	Escribir ""
	Escribir "Arreglo C:"
	Escribir "==========="
	Para i <- 1 Hasta 2 Con Paso 1 Hacer
		Para j <- 1 Hasta 2 Con Paso 1 Hacer
			Escribir "Numero (", i, ",", j, "): ", c[i, j]
		FinPara
	FinPara
FinAlgoritmo

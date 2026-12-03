// Problema 83
// Ingresar 6 numeros en una matriz de 3x2 y obtener el mayor.
Algoritmo MayorMatriz
	Definir m, i, j Como Entero
	Definir n Como Entero
	Dimension n[3, 2]

	Para i <- 1 Hasta 3 Con Paso 1 Hacer
		Para j <- 1 Hasta 2 Con Paso 1 Hacer
			Escribir Sin Saltar "Numero (", i, ",", j, "): "
			Leer n[i, j]
		FinPara
	FinPara

	m <- n[1, 1]
	Para i <- 1 Hasta 3 Con Paso 1 Hacer
		Para j <- 1 Hasta 2 Con Paso 1 Hacer
			Si n[i, j] > m Entonces
				m <- n[i, j]
			FinSi
		FinPara
	FinPara

	Escribir ""
	Escribir "Mayor: ", m
FinAlgoritmo

// Problema 78
// Ingresar 6 numeros en una matriz de 3x2 y obtener la suma.
Algoritmo SumaMatriz
	Definir s, i, j Como Entero
	Definir n Como Entero
	Dimension n[3, 2]
	s <- 0

	Para i <- 1 Hasta 3 Con Paso 1 Hacer
		Para j <- 1 Hasta 2 Con Paso 1 Hacer
			Escribir Sin Saltar "Numero (", i, ",", j, "): "
			Leer n[i, j]
		FinPara
	FinPara

	Para i <- 1 Hasta 3 Con Paso 1 Hacer
		Para j <- 1 Hasta 2 Con Paso 1 Hacer
			s <- s + n[i, j]
		FinPara
	FinPara

	Escribir ""
	Escribir "Suma: ", s
FinAlgoritmo

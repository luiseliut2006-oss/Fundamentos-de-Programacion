// Problema 79
// Matriz de 4x3, obtener la suma de cada columna.
Algoritmo SumaColumnas
	Definir s1, s2, s3, i, j Como Entero
	Definir n Como Entero
	Dimension n[4, 3]
	s1 <- 0
	s2 <- 0
	s3 <- 0

	Para i <- 1 Hasta 4 Con Paso 1 Hacer
		Para j <- 1 Hasta 3 Con Paso 1 Hacer
			Escribir Sin Saltar "Numero (", i, ",", j, "): "
			Leer n[i, j]
		FinPara
	FinPara

	Para i <- 1 Hasta 4 Con Paso 1 Hacer
		s1 <- s1 + n[i, 1]
		s2 <- s2 + n[i, 2]
		s3 <- s3 + n[i, 3]
	FinPara

	Escribir ""
	Escribir "Suma Col. 1: ", s1
	Escribir "Suma Col. 2: ", s2
	Escribir "Suma Col. 3: ", s3
FinAlgoritmo

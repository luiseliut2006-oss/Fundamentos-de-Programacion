// Problema 85
// Almacenar 9 numeros en una matriz de 3x3 y obtenerlos ordenados.
// Paso la matriz a un vector, lo ordeno con burbuja y lo regreso a la matriz.
Algoritmo OrdenarMatriz
	Definir tmp, i, j, x, LS Como Entero
	Definir n, v Como Entero
	Dimension n[3, 3], v[9]

	Para i <- 1 Hasta 3 Con Paso 1 Hacer
		Para j <- 1 Hasta 3 Con Paso 1 Hacer
			Escribir Sin Saltar "Numero (", i, ",", j, "): "
			Leer n[i, j]
		FinPara
	FinPara

	x <- 1
	Para i <- 1 Hasta 3 Con Paso 1 Hacer
		Para j <- 1 Hasta 3 Con Paso 1 Hacer
			v[x] <- n[i, j]
			x <- x + 1
		FinPara
	FinPara

	LS <- 9
	Para i <- 1 Hasta LS - 1 Con Paso 1 Hacer
		Para j <- 1 Hasta LS - 1 Con Paso 1 Hacer
			Si v[j] > v[j + 1] Entonces
				tmp <- v[j + 1]
				v[j + 1] <- v[j]
				v[j] <- tmp
			FinSi
		FinPara
	FinPara

	x <- 1
	Para i <- 1 Hasta 3 Con Paso 1 Hacer
		Para j <- 1 Hasta 3 Con Paso 1 Hacer
			n[i, j] <- v[x]
			x <- x + 1
		FinPara
	FinPara

	Escribir ""
	Escribir "Ordenado"
	Para i <- 1 Hasta 3 Con Paso 1 Hacer
		Para j <- 1 Hasta 3 Con Paso 1 Hacer
			Escribir "Numero (", i, ",", j, "): ", n[i, j]
		FinPara
	FinPara
FinAlgoritmo

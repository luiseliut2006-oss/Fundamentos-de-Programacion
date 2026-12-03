// Problema 84
// Ingresar 6 numeros en una matriz de 3x2 y ordenar cada columna.
Algoritmo OrdenarColumnas
	Definir tmp, i, j, LS Como Entero
	Definir n Como Entero
	Dimension n[3, 2]

	Para i <- 1 Hasta 3 Con Paso 1 Hacer
		Para j <- 1 Hasta 2 Con Paso 1 Hacer
			Escribir Sin Saltar "Numero (", i, ",", j, "): "
			Leer n[i, j]
		FinPara
	FinPara

	LS <- 3
	Para i <- 1 Hasta LS - 1 Con Paso 1 Hacer
		Para j <- 1 Hasta LS - 1 Con Paso 1 Hacer
			// columna 1
			Si n[j, 1] > n[j + 1, 1] Entonces
				tmp <- n[j, 1]
				n[j, 1] <- n[j + 1, 1]
				n[j + 1, 1] <- tmp
			FinSi
			// columna 2
			Si n[j, 2] > n[j + 1, 2] Entonces
				tmp <- n[j, 2]
				n[j, 2] <- n[j + 1, 2]
				n[j + 1, 2] <- tmp
			FinSi
		FinPara
	FinPara

	Escribir ""
	Escribir "Ordenado por columnas"
	Para i <- 1 Hasta 3 Con Paso 1 Hacer
		Para j <- 1 Hasta 2 Con Paso 1 Hacer
			Escribir "Numero (", i, ",", j, "): ", n[i, j]
		FinPara
	FinPara
FinAlgoritmo

// Problema 77
// Ordenar 4 numeros con el metodo de intercambio (burbuja).
Algoritmo Burbuja
	Definir tmp, i, j, LI, LS Como Entero
	Definir n Como Entero
	Dimension n[4]

	Para i <- 1 Hasta 4 Con Paso 1 Hacer
		Escribir Sin Saltar "Numero ", i, ": "
		Leer n[i]
	FinPara

	LI <- 1
	LS <- 4
	Para i <- LI Hasta LS - 1 Con Paso 1 Hacer
		Para j <- LI Hasta LS - 1 Con Paso 1 Hacer
			Si n[j] > n[j + 1] Entonces
				tmp <- n[j]
				n[j] <- n[j + 1]
				n[j + 1] <- tmp
			FinSi
		FinPara
	FinPara

	Escribir ""
	Escribir "Ordenado"
	Para i <- 1 Hasta 4 Con Paso 1 Hacer
		Escribir "Numero ", i, ": ", n[i]
	FinPara
FinAlgoritmo

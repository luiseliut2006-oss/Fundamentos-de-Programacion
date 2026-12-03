// Problema 102
// Ordenar 4 numeros con burbuja usando un procedimiento.
// Los arreglos en PSeInt siempre se pasan por referencia.

SubProceso Ordenar(n)
	Definir tmp, i, j, LI, LS Como Entero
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
FinSubProceso

Algoritmo ProcedimientoBurbuja
	Definir i Como Entero
	Definir n Como Entero
	Dimension n[4]

	Para i <- 1 Hasta 4 Con Paso 1 Hacer
		Escribir Sin Saltar "Numero ", i, ": "
		Leer n[i]
	FinPara

	Ordenar(n)

	Escribir ""
	Escribir "Ordenado"
	Para i <- 1 Hasta 4 Con Paso 1 Hacer
		Escribir "Numero ", i, ": ", n[i]
	FinPara
FinAlgoritmo

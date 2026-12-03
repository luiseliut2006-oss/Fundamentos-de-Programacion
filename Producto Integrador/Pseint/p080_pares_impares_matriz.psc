// Problema 80
// Matriz de 3x2, obtener la cantidad de pares e impares.
Algoritmo ParesImparesMatriz
	Definir cp, ci, i, j Como Entero
	Definir n Como Entero
	Dimension n[3, 2]
	cp <- 0
	ci <- 0

	Para i <- 1 Hasta 3 Con Paso 1 Hacer
		Para j <- 1 Hasta 2 Con Paso 1 Hacer
			Escribir Sin Saltar "Numero (", i, ",", j, "): "
			Leer n[i, j]
		FinPara
	FinPara

	Para i <- 1 Hasta 3 Con Paso 1 Hacer
		Para j <- 1 Hasta 2 Con Paso 1 Hacer
			Si n[i, j] MOD 2 = 0 Entonces
				cp <- cp + 1
			SiNo
				ci <- ci + 1
			FinSi
		FinPara
	FinPara

	Escribir ""
	Escribir "Cant. Pares: ", cp
	Escribir "Cant. Impares: ", ci
FinAlgoritmo

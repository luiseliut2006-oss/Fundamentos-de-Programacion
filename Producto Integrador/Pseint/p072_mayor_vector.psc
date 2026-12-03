// Problema 72
// Dados 5 numeros, obtener el numero mayor.
Algoritmo MayorVector
	Definir m, i Como Entero
	Definir n Como Entero
	Dimension n[5]
	m <- 0

	Para i <- 1 Hasta 5 Con Paso 1 Hacer
		Escribir Sin Saltar "Numero ", i, ": "
		Leer n[i]
	FinPara

	Para i <- 1 Hasta 5 Con Paso 1 Hacer
		Si n[i] > m Entonces
			m <- n[i]
		FinSi
	FinPara

	Escribir ""
	Escribir "Mayor: ", m
FinAlgoritmo

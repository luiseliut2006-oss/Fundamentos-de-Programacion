// Problema 73
// Dados 5 numeros y un divisor, cuantos numeros son multiplos del divisor.
Algoritmo MultiplosVector
	Definir d, i, c Como Entero
	Definir n Como Entero
	Dimension n[5]
	c <- 0

	Para i <- 1 Hasta 5 Con Paso 1 Hacer
		Escribir Sin Saltar "Numero ", i, ": "
		Leer n[i]
	FinPara
	Escribir Sin Saltar "Divisor: "
	Leer d

	Para i <- 1 Hasta 5 Con Paso 1 Hacer
		Si n[i] MOD d = 0 Entonces
			c <- c + 1
		FinSi
	FinPara

	Escribir ""
	Escribir "Cantidad: ", c
FinAlgoritmo

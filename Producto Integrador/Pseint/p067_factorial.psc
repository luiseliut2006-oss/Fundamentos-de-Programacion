// Problema 67
// Factorial de un numero (3! = 1 x 2 x 3 = 6)
Algoritmo Factorial
	Definir n, f, i Como Entero

	Escribir Sin Saltar "Numero: "
	Leer n

	f <- 1
	Para i <- 1 Hasta n Con Paso 1 Hacer
		f <- f * i
	FinPara

	Escribir ""
	Escribir "Factorial: ", f
FinAlgoritmo

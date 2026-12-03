// Problema 100
// Factorial de un numero usando una funcion.

Funcion f <- Factorial(num)
	Definir f, i Como Entero
	f <- 1
	Para i <- 1 Hasta num Con Paso 1 Hacer
		f <- f * i
	FinPara
FinFuncion

Algoritmo FuncionFactorial
	Definir n, f Como Entero

	Escribir Sin Saltar "Numero: "
	Leer n

	f <- Factorial(n)

	Escribir ""
	Escribir "Factorial: ", f
FinAlgoritmo

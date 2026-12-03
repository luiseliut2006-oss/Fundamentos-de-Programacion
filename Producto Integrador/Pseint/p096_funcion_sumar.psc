// Problema 96
// Dados dos numeros enteros, hallar la suma usando una funcion.

Funcion s <- Sumar(num1, num2)
	Definir s Como Entero
	s <- num1 + num2
FinFuncion

Algoritmo FuncionSumar
	Definir n1, n2, s Como Entero

	Escribir Sin Saltar "Numero 1: "
	Leer n1
	Escribir Sin Saltar "Numero 2: "
	Leer n2

	s <- Sumar(n1, n2)

	Escribir ""
	Escribir "Suma: ", s
FinAlgoritmo

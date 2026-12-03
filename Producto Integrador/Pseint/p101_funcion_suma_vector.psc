// Problema 101
// Dados 5 numeros, obtener la suma usando una funcion (el arreglo es el parametro).

Funcion s <- Sumar(num)
	Definir s, i Como Entero
	s <- 0
	Para i <- 1 Hasta 5 Con Paso 1 Hacer
		s <- s + num[i]
	FinPara
FinFuncion

Algoritmo FuncionSumaVector
	Definir s, i Como Entero
	Definir n Como Entero
	Dimension n[5]

	Para i <- 1 Hasta 5 Con Paso 1 Hacer
		Escribir Sin Saltar "Numero ", i, ": "
		Leer n[i]
	FinPara

	s <- Sumar(n)

	Escribir ""
	Escribir "Suma: ", s
FinAlgoritmo

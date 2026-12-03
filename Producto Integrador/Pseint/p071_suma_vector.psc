// Problema 71
// Dados 5 numeros, obtener la suma (usando un arreglo).
Algoritmo SumaVector
	Definir s, i Como Entero
	Definir n Como Entero
	Dimension n[5]
	s <- 0

	Para i <- 1 Hasta 5 Con Paso 1 Hacer
		Escribir Sin Saltar "Numero ", i, ": "
		Leer n[i]
	FinPara

	Para i <- 1 Hasta 5 Con Paso 1 Hacer
		s <- s + n[i]
	FinPara

	Escribir ""
	Escribir "Suma: ", s
FinAlgoritmo

// Problema 74
// Dados 5 numeros, obtener la cantidad de numeros primos ingresados.
Algoritmo PrimosVector
	Definir c, i, j Como Entero
	Definir flag Como Logico
	Definir n Como Entero
	Dimension n[5]
	c <- 0

	Para i <- 1 Hasta 5 Con Paso 1 Hacer
		Escribir Sin Saltar "Numero ", i, ": "
		Leer n[i]
	FinPara

	Para i <- 1 Hasta 5 Con Paso 1 Hacer
		flag <- Verdadero
		j <- 2
		Mientras j <= trunc(n[i] / 2) Y flag Hacer
			Si n[i] MOD j = 0 Entonces
				flag <- Falso
			FinSi
			j <- j + 1
		FinMientras
		Si flag Entonces
			c <- c + 1
		FinSi
	FinPara

	Escribir ""
	Escribir "Cantidad: ", c
FinAlgoritmo

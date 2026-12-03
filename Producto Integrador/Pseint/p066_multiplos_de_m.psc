// Problema 66
// Hallar cuantos multiplos de M hay en un rango de numeros enteros.
Algoritmo MultiplosDeM
	Definir ni, nf, nm, c, i Como Entero
	c <- 0

	Escribir Sin Saltar "Num. Inicial: "
	Leer ni
	Escribir Sin Saltar "Num. Final: "
	Leer nf
	Escribir Sin Saltar "Num. Multiplo: "
	Leer nm

	Para i <- ni Hasta nf Con Paso 1 Hacer
		Si i MOD nm = 0 Entonces
			c <- c + 1
		FinSi
	FinPara

	Escribir ""
	Escribir "Cantidad: ", c
FinAlgoritmo

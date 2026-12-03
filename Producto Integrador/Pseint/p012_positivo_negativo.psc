// Problema 12
// Determinar si un numero entero es positivo, negativo o neutro.
Algoritmo PositivoNegativo
	Definir n Como Entero
	Definir r Como Caracter

	Escribir Sin Saltar "Numero: "
	Leer n

	Si n > 0 Entonces
		r <- "POSITIVO"
	FinSi
	Si n < 0 Entonces
		r <- "NEGATIVO"
	FinSi
	Si n = 0 Entonces
		r <- "NEUTRO"
	FinSi

	Escribir ""
	Escribir "Resultado: ", r
FinAlgoritmo

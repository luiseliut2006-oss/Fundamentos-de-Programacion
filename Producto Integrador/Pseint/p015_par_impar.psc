// Problema 15
// Determinar si un numero entero es par o impar.
Algoritmo ParImpar
	Definir n Como Entero
	Definir r Como Caracter

	Escribir Sin Saltar "Numero: "
	Leer n

	Si n MOD 2 = 0 Entonces
		r <- "PAR"
	SiNo
		r <- "IMPAR"
	FinSi

	Escribir ""
	Escribir "Resultado: ", r
FinAlgoritmo

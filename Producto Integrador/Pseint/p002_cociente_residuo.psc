// Problema 2
// Hallar el cociente y el residuo de dos numeros enteros.
Algoritmo CocienteResiduo
	Definir n1, n2, c, r Como Entero

	Escribir Sin Saltar "Numero 1: "
	Leer n1
	Escribir Sin Saltar "Numero 2: "
	Leer n2

	c <- trunc(n1 / n2)
	r <- n1 MOD n2

	Escribir ""
	Escribir "Cociente: ", c
	Escribir "Residuo: ", r
FinAlgoritmo

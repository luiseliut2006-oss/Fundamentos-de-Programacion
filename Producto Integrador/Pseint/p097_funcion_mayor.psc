// Problema 97
// Dados dos numeros enteros diferentes, devolver el mayor usando una funcion.

Funcion m <- Mayor(n1, n2)
	Definir m Como Entero
	m <- 0
	Si n1 > n2 Entonces
		m <- n1
	FinSi
	Si n2 > n1 Entonces
		m <- n2
	FinSi
FinFuncion

Algoritmo FuncionMayor
	Definir n1, n2, m Como Entero

	Escribir Sin Saltar "Numero 1: "
	Leer n1
	Escribir Sin Saltar "Numero 2: "
	Leer n2

	m <- Mayor(n1, n2)

	Escribir ""
	Escribir "Mayor: ", m
FinAlgoritmo

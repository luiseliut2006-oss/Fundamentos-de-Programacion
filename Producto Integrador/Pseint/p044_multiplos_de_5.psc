// Problema 44
// Obtener la cantidad de multiplos de 5 en los primeros N numeros.
Algoritmo MultiplosDe5
	Definir i, n, c Como Entero
	c <- 0

	Escribir Sin Saltar "Numero: "
	Leer n

	i <- 1
	Mientras i <= n Hacer
		Si i MOD 5 = 0 Entonces
			c <- c + 1
		FinSi
		i <- i + 1
	FinMientras

	Escribir ""
	Escribir "Cantidad: ", c
FinAlgoritmo

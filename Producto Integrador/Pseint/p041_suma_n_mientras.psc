// Problema 41
// Obtener la suma de los primeros N numeros naturales positivos.
Algoritmo SumaNMientras
	Definir i, n, s Como Entero
	s <- 0

	Escribir Sin Saltar "Numero: "
	Leer n

	i <- 1
	Mientras i <= n Hacer
		s <- s + i
		i <- i + 1
	FinMientras

	Escribir ""
	Escribir "Suma: ", s
FinAlgoritmo

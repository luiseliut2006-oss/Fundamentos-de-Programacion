// Problema 48
// Dados 2 numeros, decir si son amigos (ej. 220 y 284).
Algoritmo NumerosAmigos
	Definir i, n1, n2, s1, s2 Como Entero
	Definir r Como Caracter
	s1 <- 0
	s2 <- 0

	Escribir Sin Saltar "Numero 1: "
	Leer n1
	Escribir Sin Saltar "Numero 2: "
	Leer n2

	i <- 1
	Mientras i <= trunc(n1 / 2) Hacer
		Si n1 MOD i = 0 Entonces
			s1 <- s1 + i
		FinSi
		i <- i + 1
	FinMientras

	i <- 1
	Mientras i <= trunc(n2 / 2) Hacer
		Si n2 MOD i = 0 Entonces
			s2 <- s2 + i
		FinSi
		i <- i + 1
	FinMientras

	Si n1 = s2 Y n2 = s1 Entonces
		r <- "SON AMIGOS"
	SiNo
		r <- "NO SON AMIGOS"
	FinSi

	Escribir ""
	Escribir "Resultado: ", r
FinAlgoritmo

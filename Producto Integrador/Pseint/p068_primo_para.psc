// Problema 68
// Determinar si un numero es primo.
// En el libro es con Para y "salir", pero PSeInt no tiene salir,
// asi que lo hago con Mientras y la bandera.
Algoritmo PrimoPara
	Definir n, i Como Entero
	Definir flag Como Logico
	Definir r Como Caracter

	Escribir Sin Saltar "Numero: "
	Leer n

	flag <- Verdadero
	i <- 2
	Mientras i <= trunc(n / 2) Y flag Hacer
		Si n MOD i = 0 Entonces
			flag <- Falso
		FinSi
		i <- i + 1
	FinMientras

	Si flag Entonces
		r <- "ES PRIMO"
	SiNo
		r <- "NO ES PRIMO"
	FinSi

	Escribir ""
	Escribir "Respuesta: ", r
FinAlgoritmo

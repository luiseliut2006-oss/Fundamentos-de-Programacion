// Problema 53
// Dado un numero, determinar si es primo.
// PSeInt no tiene "salir del bucle", entonces la bandera va en la condicion.
Algoritmo PrimoMientras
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

// Problema 54
// Dado un numero y su base, determinar si el numero pertenece a esa base.
Algoritmo NumeroBase
	Definir n, b, d Como Entero
	Definir flag Como Logico
	Definir r Como Caracter

	Escribir Sin Saltar "Numero: "
	Leer n
	Escribir Sin Saltar "Base: "
	Leer b

	flag <- Verdadero
	Mientras n > 0 Y flag Hacer
		d <- n MOD 10
		n <- trunc(n / 10)
		Si d >= b Entonces
			flag <- Falso
		FinSi
	FinMientras

	Si flag Entonces
		r <- "BASE CORRECTA"
	SiNo
		r <- "BASE INCORRECTA"
	FinSi

	Escribir ""
	Escribir "Resultado: ", r
FinAlgoritmo

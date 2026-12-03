// Problema 47
// Dado un numero, devolver el digito mayor.
Algoritmo DigitoMayor
	Definir d, m, n Como Entero
	m <- 0

	Escribir Sin Saltar "Numero: "
	Leer n

	Mientras n > 0 Hacer
		d <- n MOD 10
		Si d > m Entonces
			m <- d
		FinSi
		n <- trunc(n / 10)
	FinMientras

	Escribir ""
	Escribir "Digito mayor: ", m
FinAlgoritmo

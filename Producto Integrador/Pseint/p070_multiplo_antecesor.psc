// Problema 70
// Dado un numero y un divisor, hallar el multiplo antecesor al numero.
// ej: N = 21, D = 3 -> 18
Algoritmo MultiploAntecesor
	Definir n, d, i, r Como Entero
	r <- 0

	Escribir Sin Saltar "Numero: "
	Leer n
	Escribir Sin Saltar "Divisor: "
	Leer d

	i <- n - 1
	Mientras i >= 1 Y r = 0 Hacer
		Si i MOD d = 0 Entonces
			r <- i
		FinSi
		i <- i - 1
	FinMientras

	Escribir ""
	Escribir "Respuesta: ", r
FinAlgoritmo

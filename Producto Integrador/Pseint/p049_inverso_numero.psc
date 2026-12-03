// Problema 49
// Dado un numero, devolver el inverso del numero.
Algoritmo InversoNumero
	Definir d, n, i Como Entero
	i <- 0

	Escribir Sin Saltar "Numero: "
	Leer n

	Mientras n > 0 Hacer
		d <- n MOD 10
		n <- trunc(n / 10)
		i <- i * 10 + d
	FinMientras

	Escribir ""
	Escribir "Inverso: ", i
FinAlgoritmo

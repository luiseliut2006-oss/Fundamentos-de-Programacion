// Problema 6
// Dado un numero de 5 digitos, devolver el numero en orden inverso.
Algoritmo Inverso5Digitos
	Definir n, ni, r Como Entero

	Escribir Sin Saltar "Numero: "
	Leer n

	r <- n MOD 10
	n <- trunc(n / 10)
	ni <- r * 10

	r <- n MOD 10
	n <- trunc(n / 10)
	ni <- (ni + r) * 10

	r <- n MOD 10
	n <- trunc(n / 10)
	ni <- (ni + r) * 10

	r <- n MOD 10
	n <- trunc(n / 10)
	ni <- (ni + r) * 10

	ni <- ni + n

	Escribir ""
	Escribir "Inverso: ", ni
FinAlgoritmo

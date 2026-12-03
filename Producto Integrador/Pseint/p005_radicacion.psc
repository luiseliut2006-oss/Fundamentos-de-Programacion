// Problema 5
// Hallar la raiz n-esima de a.
Algoritmo Radicacion
	Definir a, n, r Como Entero

	Escribir Sin Saltar "a: "
	Leer a
	Escribir Sin Saltar "n: "
	Leer n

	// el 0.0000001 es por si la potencia da 3.99999 en vez de 4
	r <- trunc(a ^ (1 / n) + 0.0000001)

	Escribir ""
	Escribir "Radicacion: ", r
FinAlgoritmo

// Problema 91
// Obtener los N primeros caracteres de un nombre.
Algoritmo PrimerosCaracteres
	Definir n, r Como Caracter
	Definir c Como Entero

	Escribir Sin Saltar "Nombre: "
	Leer n
	Escribir Sin Saltar "Cantidad: "
	Leer c

	r <- Subcadena(n, 1, c)

	Escribir ""
	Escribir "Respuesta: ", r
FinAlgoritmo

// Problema 93
// Determinar cuantas veces se repite una letra en una frase.
Algoritmo RepeticionesLetra
	Definir f, l Como Caracter
	Definir c, i Como Entero
	c <- 0

	Escribir Sin Saltar "Frase: "
	Leer f
	Escribir Sin Saltar "Letra: "
	Leer l

	Para i <- 1 Hasta Longitud(f) Con Paso 1 Hacer
		Si Mayusculas(Subcadena(f, i, i)) = Mayusculas(Subcadena(l, 1, 1)) Entonces
			c <- c + 1
		FinSi
	FinPara

	Escribir ""
	Escribir "Cantidad: ", c
FinAlgoritmo

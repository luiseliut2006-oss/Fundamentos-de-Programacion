// Problema 88
// Dado un caracter devolver su codigo ASCII.
// PSeInt no trae una funcion para el ASCII, asi que busco el caracter
// en una cadena con los caracteres imprimibles (del 32 al 126) en orden.
Algoritmo CodigoAscii
	Definir c, tabla Como Caracter
	Definir a, i Como Entero

	tabla <- Concatenar(" !", '"')
	tabla <- Concatenar(tabla, "#$%&")
	tabla <- Concatenar(tabla, "'")
	tabla <- Concatenar(tabla, "()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\]^_`abcdefghijklmnopqrstuvwxyz{|}~")

	Escribir Sin Saltar "Caracter: "
	Leer c
	c <- Subcadena(c, 1, 1)

	a <- 0
	i <- 1
	Mientras i <= Longitud(tabla) Y a = 0 Hacer
		Si Subcadena(tabla, i, i) = c Entonces
			a <- i + 31
		FinSi
		i <- i + 1
	FinMientras

	Escribir ""
	Escribir "ASCII: ", a
FinAlgoritmo

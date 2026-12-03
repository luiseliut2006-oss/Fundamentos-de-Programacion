// Problema 90
// Dado un caracter, determinar si es una letra, numero o simbolo.
// En vez del codigo ASCII comparo directo con los caracteres,
// que es lo mismo: "0".."9" son 48..57 y "A".."Z" son 65..90.
Algoritmo LetraNumeroSimbolo
	Definir c, r Como Caracter

	Escribir Sin Saltar "Caracter: "
	Leer c
	c <- Mayusculas(Subcadena(c, 1, 1))

	Si c >= "0" Y c <= "9" Entonces
		r <- "ES NUMERO"
	SiNo
		Si c >= "A" Y c <= "Z" Entonces
			r <- "ES LETRA"
		SiNo
			r <- "ES SIMBOLO"
		FinSi
	FinSi

	Escribir ""
	Escribir "Resultado: ", r
FinAlgoritmo

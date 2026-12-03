// Problema 13
// Dado un caracter determinar si es una vocal.
Algoritmo EsVocal
	Definir c, r Como Caracter

	Escribir Sin Saltar "Caracter: "
	Leer c

	r <- "NO ES VOCAL"
	Si c = "a" O c = "A" Entonces
		r <- "ES VOCAL"
	FinSi
	Si c = "e" O c = "E" Entonces
		r <- "ES VOCAL"
	FinSi
	Si c = "i" O c = "I" Entonces
		r <- "ES VOCAL"
	FinSi
	Si c = "o" O c = "O" Entonces
		r <- "ES VOCAL"
	FinSi
	Si c = "u" O c = "U" Entonces
		r <- "ES VOCAL"
	FinSi

	Escribir ""
	Escribir "Resultado: ", r
FinAlgoritmo

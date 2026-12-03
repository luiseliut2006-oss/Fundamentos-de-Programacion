// Problema 89
// Al ingresar una letra determinar si es una vocal (la paso a mayuscula primero).
Algoritmo VocalMayuscula
	Definir l, r Como Caracter

	Escribir Sin Saltar "Letra: "
	Leer l
	l <- Mayusculas(l)

	Si l = "A" Entonces
		r <- "ES VOCAL"
	SiNo
		Si l = "E" Entonces
			r <- "ES VOCAL"
		SiNo
			Si l = "I" Entonces
				r <- "ES VOCAL"
			SiNo
				Si l = "O" Entonces
					r <- "ES VOCAL"
				SiNo
					Si l = "U" Entonces
						r <- "ES VOCAL"
					SiNo
						r <- "NO ES VOCAL"
					FinSi
				FinSi
			FinSi
		FinSi
	FinSi

	Escribir ""
	Escribir "Respuesta: ", r
FinAlgoritmo

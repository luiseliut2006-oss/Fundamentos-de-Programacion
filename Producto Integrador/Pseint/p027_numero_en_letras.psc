// Problema 27
// Dado un numero de un digito (0 al 9), devolverlo en letras.
Algoritmo NumeroEnLetras
	Definir n Como Entero
	Definir l Como Caracter
	l <- ""

	Escribir Sin Saltar "Numero: "
	Leer n

	Segun n Hacer
		0:
			l <- "CERO"
		1:
			l <- "UNO"
		2:
			l <- "DOS"
		3:
			l <- "TRES"
		4:
			l <- "CUATRO"
		5:
			l <- "CINCO"
		6:
			l <- "SEIS"
		7:
			l <- "SIETE"
		8:
			l <- "OCHO"
		9:
			l <- "NUEVE"
	FinSegun

	Escribir ""
	Escribir "Letra: ", l
FinAlgoritmo

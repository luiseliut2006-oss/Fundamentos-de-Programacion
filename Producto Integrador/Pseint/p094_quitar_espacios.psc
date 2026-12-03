// Problema 94
// Dada una frase, devolverla sin espacios en blanco.
// Voy cortando la frase cada vez que encuentro un espacio.
Algoritmo QuitarEspacios
	Definir f1, f2, t Como Caracter
	Definir i, p Como Entero
	f2 <- ""

	Escribir Sin Saltar "Frase: "
	Leer f1

	p <- 1
	Para i <- 1 Hasta Longitud(f1) Con Paso 1 Hacer
		Si Subcadena(f1, i, i) = " " Entonces
			t <- Subcadena(f1, p, i - 1)
			p <- i + 1
			f2 <- Concatenar(f2, t)
		FinSi
	FinPara
	t <- Subcadena(f1, p, Longitud(f1))
	f2 <- Concatenar(f2, t)

	Escribir ""
	Escribir "Frase sin espacios: ", f2
FinAlgoritmo

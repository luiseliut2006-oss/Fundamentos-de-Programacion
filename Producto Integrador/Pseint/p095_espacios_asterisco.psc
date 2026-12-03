// Problema 95
// Dada una frase, cambiar los espacios en blanco por *
Algoritmo EspaciosAsterisco
	Definir f1, f2, c Como Caracter
	Definir i Como Entero
	f2 <- ""

	Escribir Sin Saltar "Frase: "
	Leer f1

	Para i <- 1 Hasta Longitud(f1) Con Paso 1 Hacer
		c <- Subcadena(f1, i, i)
		Si c = " " Entonces
			c <- "*"
		FinSi
		f2 <- Concatenar(f2, c)
	FinPara

	Escribir ""
	Escribir "Frase encriptada: ", f2
FinAlgoritmo

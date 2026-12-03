Algoritmo Programa2
	Definir f, c, abrir Como Entero
	Definir esCopa, esTronco Como Logico

	Dimension figura[10, 10]
	Definir figura Como Caracter

	Para f <- 0 Hasta 9 Hacer
		Si f <= 3 Entonces
			abrir <- f
		SiNo
			abrir <- f - 2
		FinSi

		Para c <- 0 Hasta 9 Hacer
			esCopa <- f <= 6 Y c >= 4 - abrir Y c <= 5 + abrir
			esTronco <- (f = 7 O f = 8) Y (c = 4 O c = 5)

			Si esCopa O esTronco Entonces
				figura[f, c] <- "*"
			SiNo
				figura[f, c] <- " "
			FinSi
		FinPara
	FinPara

	Para f <- 0 Hasta 9 Hacer
		Para c <- 0 Hasta 9 Hacer
			Escribir Sin Saltar figura[f, c]
		FinPara
		Escribir ""
	FinPara
FinAlgoritmo

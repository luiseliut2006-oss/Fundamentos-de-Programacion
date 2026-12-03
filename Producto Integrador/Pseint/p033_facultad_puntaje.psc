// Problema 33
// Segun el puntaje obtenido, determinar la facultad a la que ingreso.
// Sistemas 100, Electronica 90, Industrial 80, Administracion 70
Algoritmo FacultadPuntaje
	Definir p Como Entero
	Definir f Como Caracter

	Escribir Sin Saltar "Puntaje: "
	Leer p

	Si p >= 70 Y p <= 79 Entonces
		f <- "ADMINISTRACION"
	SiNo
		Si p >= 80 Y p <= 89 Entonces
			f <- "INDUSTRIAL"
		SiNo
			Si p >= 90 Y p <= 99 Entonces
				f <- "ELECTRONICA"
			SiNo
				Si p >= 100 Entonces
					f <- "SISTEMAS"
				SiNo
					f <- "NINGUNA"
				FinSi
			FinSi
		FinSi
	FinSi

	Escribir ""
	Escribir "Facultad: ", f
FinAlgoritmo

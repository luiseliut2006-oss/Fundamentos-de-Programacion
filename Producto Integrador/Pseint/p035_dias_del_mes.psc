// Problema 35
// Dado el mes y el año, determinar el nombre del mes y cuantos dias tiene.
Algoritmo DiasDelMes
	Definir m, a, d Como Entero
	Definir ml Como Caracter
	d <- 0
	ml <- ""

	Escribir Sin Saltar "Mes: "
	Leer m
	Escribir Sin Saltar "Año: "
	Leer a

	Segun m Hacer
		1:
			d <- 31
			ml <- "ENERO"
		2:
			// bisiesto: multiplo de 4 pero no de 100, o multiplo de 400
			Si a MOD 4 = 0 Y (a MOD 100 <> 0 O a MOD 400 = 0) Entonces
				d <- 29
			SiNo
				d <- 28
			FinSi
			ml <- "FEBRERO"
		3:
			d <- 31
			ml <- "MARZO"
		4:
			d <- 30
			ml <- "ABRIL"
		5:
			d <- 31
			ml <- "MAYO"
		6:
			d <- 30
			ml <- "JUNIO"
		7:
			d <- 31
			ml <- "JULIO"
		8:
			d <- 31
			ml <- "AGOSTO"
		9:
			d <- 30
			ml <- "SEPTIEMBRE"
		10:
			d <- 31
			ml <- "OCTUBRE"
		11:
			d <- 30
			ml <- "NOVIEMBRE"
		12:
			d <- 31
			ml <- "DICIEMBRE"
	FinSegun

	Escribir ""
	Escribir "Mes: ", ml
	Escribir "Dias: ", d
FinAlgoritmo

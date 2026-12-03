// Problema 26
// Al ingresar un numero entre 1 y 4, devolver la estacion del año.
Algoritmo EstacionNumero
	Definir n Como Entero
	Definir est Como Caracter
	est <- ""

	Escribir Sin Saltar "Numero: "
	Leer n

	Segun n Hacer
		1:
			est <- "VERANO"
		2:
			est <- "OTOÑO"
		3:
			est <- "INVIERNO"
		4:
			est <- "PRIMAVERA"
	FinSegun

	Escribir ""
	Escribir "Estacion: ", est
FinAlgoritmo

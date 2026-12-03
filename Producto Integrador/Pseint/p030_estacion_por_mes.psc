// Problema 30
// Al ingresar el numero de un mes, devolver la estacion del año.
Algoritmo EstacionPorMes
	Definir m Como Entero
	Definir est Como Caracter
	est <- ""

	Escribir Sin Saltar "Mes: "
	Leer m

	Segun m Hacer
		1, 2, 3:
			est <- "VERANO"
		4, 5, 6:
			est <- "OTOÑO"
		7, 8, 9:
			est <- "INVIERNO"
		10, 11, 12:
			est <- "PRIMAVERA"
	FinSegun

	Escribir ""
	Escribir "Estacion: ", est
FinAlgoritmo

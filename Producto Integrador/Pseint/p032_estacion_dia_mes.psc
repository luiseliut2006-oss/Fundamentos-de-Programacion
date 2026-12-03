// Problema 32
// Al ingresar el dia y el mes, devolver la estacion del año.
//   Verano: 21 dic - 20 mar      Otoño: 21 mar - 21 jun
//   Invierno: 22 jun - 22 sep    Primavera: 23 sep - 20 dic
Algoritmo EstacionDiaMes
	Definir d, m Como Entero
	Definir est Como Caracter
	est <- ""

	Escribir Sin Saltar "Dia: "
	Leer d
	Escribir Sin Saltar "Mes: "
	Leer m

	Segun m Hacer
		1, 2, 3:
			est <- "VERANO"
			Si m = 3 Y d > 20 Entonces
				est <- "OTOÑO"
			FinSi
		4, 5, 6:
			est <- "OTOÑO"
			Si m = 6 Y d > 21 Entonces
				est <- "INVIERNO"
			FinSi
		7, 8, 9:
			est <- "INVIERNO"
			Si m = 9 Y d > 22 Entonces
				est <- "PRIMAVERA"
			FinSi
		10, 11, 12:
			est <- "PRIMAVERA"
			Si m = 12 Y d > 20 Entonces
				est <- "VERANO"
			FinSi
	FinSegun

	Escribir ""
	Escribir "Estacion: ", est
FinAlgoritmo

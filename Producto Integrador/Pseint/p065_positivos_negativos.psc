// Problema 65
// En un rango, cantidad de numeros positivos y negativos (el 0 no cuenta).
Algoritmo PositivosNegativos
	Definir ni, nf, cp, cn, i Como Entero
	cp <- 0
	cn <- 0

	Escribir Sin Saltar "Num. Inicial: "
	Leer ni
	Escribir Sin Saltar "Num. Final: "
	Leer nf

	Para i <- ni Hasta nf Con Paso 1 Hacer
		Si i <> 0 Entonces
			Si i < 0 Entonces
				cn <- cn + 1
			SiNo
				cp <- cp + 1
			FinSi
		FinSi
	FinPara

	Escribir ""
	Escribir "Cant. Positivo: ", cp
	Escribir "Cant. Negativo: ", cn
FinAlgoritmo

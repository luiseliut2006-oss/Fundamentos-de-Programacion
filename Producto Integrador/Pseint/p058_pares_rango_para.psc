// Problema 58
// Cantidad de numeros pares en un rango (con Para).
Algoritmo ParesRangoPara
	Definir i, ni, nf, cp Como Entero
	cp <- 0

	Escribir Sin Saltar "Num. Inicial: "
	Leer ni
	Escribir Sin Saltar "Num. Final: "
	Leer nf

	ni <- ni + 1
	nf <- nf - 1
	Para i <- ni Hasta nf Con Paso 1 Hacer
		Si i MOD 2 = 0 Entonces
			cp <- cp + 1
		FinSi
	FinPara

	Escribir ""
	Escribir "Cant. Pares: ", cp
FinAlgoritmo

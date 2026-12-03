// Problema 60
// Suma de pares e impares de los primeros N enteros positivos.
Algoritmo SumaParesImpares
	Definir i, n, spar, simp Como Entero
	spar <- 0
	simp <- 0

	Escribir Sin Saltar "Numero: "
	Leer n

	Para i <- 1 Hasta n Con Paso 2 Hacer
		simp <- simp + i
	FinPara

	Para i <- 2 Hasta n Con Paso 2 Hacer
		spar <- spar + i
	FinPara

	Escribir ""
	Escribir "Suma pares: ", spar
	Escribir "Suma impares: ", simp
FinAlgoritmo

// Problema 56
// Obtener la suma de los primeros N numeros naturales (con Para).
Algoritmo SumaNPara
	Definir i, n, s Como Entero
	s <- 0

	Escribir Sin Saltar "Numero: "
	Leer n

	Para i <- 1 Hasta n Con Paso 1 Hacer
		s <- s + i
	FinPara

	Escribir ""
	Escribir "Suma: ", s
FinAlgoritmo

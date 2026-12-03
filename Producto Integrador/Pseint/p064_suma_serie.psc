// Problema 64
// Suma de la serie 1/2 + 2/3 + 3/4 + ... hasta N
Algoritmo SumaSerie
	Definir n, i Como Entero
	Definir s Como Real
	s <- 0

	Escribir Sin Saltar "Numero: "
	Leer n

	Para i <- 1 Hasta n - 1 Con Paso 1 Hacer
		s <- s + (i / (i + 1))
	FinPara

	Escribir ""
	Escribir "Suma: ", redon(s * 10000) / 10000
FinAlgoritmo

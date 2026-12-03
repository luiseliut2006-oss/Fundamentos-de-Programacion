// Problema 62
// Numero perfecto: la suma de sus divisores es igual al numero (ej. 6 = 1+2+3).
Algoritmo NumeroPerfecto
	Definir n, s, i Como Entero
	Definir r Como Caracter
	s <- 0

	Escribir Sin Saltar "Numero: "
	Leer n

	Para i <- 1 Hasta trunc(n / 2) Con Paso 1 Hacer
		Si n MOD i = 0 Entonces
			s <- s + i
		FinSi
	FinPara

	Si n = s Entonces
		r <- "PERFECTO"
	SiNo
		r <- "NO ES PERFECTO"
	FinSi

	Escribir ""
	Escribir "Resultado: ", r
FinAlgoritmo

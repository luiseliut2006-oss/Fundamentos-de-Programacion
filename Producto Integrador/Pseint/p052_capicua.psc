// Problema 52
// Determinar si un numero es capicua.
Algoritmo Capicua
	Definir n, i, d, t Como Entero
	Definir r Como Caracter
	i <- 0

	Escribir Sin Saltar "Numero: "
	Leer n

	t <- n
	Mientras t > 0 Hacer
		d <- t MOD 10
		t <- trunc(t / 10)
		i <- i * 10 + d
	FinMientras

	Si n = i Entonces
		r <- "ES CAPICUA"
	SiNo
		r <- "NO ES CAPICUA"
	FinSi

	Escribir ""
	Escribir "Resultado: ", r
FinAlgoritmo

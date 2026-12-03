// Problema 50
// Numero cubo perfecto (armstrong): la suma de los cubos de sus digitos da el numero.
Algoritmo CuboPerfecto
	Definir t, d, s, n Como Entero
	Definir r Como Caracter
	s <- 0

	Escribir Sin Saltar "Numero: "
	Leer n

	t <- n
	Mientras t > 0 Hacer
		d <- t MOD 10
		t <- trunc(t / 10)
		s <- s + d ^ 3
	FinMientras

	Si n = s Entonces
		r <- "CUBO PERFECTO"
	SiNo
		r <- "NO ES CUBO PERFECTO"
	FinSi

	Escribir ""
	Escribir "Resultado: ", r
FinAlgoritmo

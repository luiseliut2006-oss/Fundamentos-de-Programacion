// Problema 8
// Interes compuesto:  M = (1 + r%)^t * C  ,  I = M - C
Algoritmo InteresCompuesto
	Definir c, r, t, i, m Como Real

	Escribir Sin Saltar "Capital: "
	Leer c
	Escribir Sin Saltar "Tasa de interes: "
	Leer r
	Escribir Sin Saltar "Tiempo: "
	Leer t

	m <- (1 + r / 100) ^ t * c
	i <- m - c

	Escribir ""
	Escribir "Interes: ", redon(i * 100) / 100
	Escribir "Monto: ", redon(m * 100) / 100
FinAlgoritmo

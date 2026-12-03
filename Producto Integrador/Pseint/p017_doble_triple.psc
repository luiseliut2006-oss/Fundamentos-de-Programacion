// Problema 17
// Dado un numero, devolver el doble si no es par; si es par el triple.
Algoritmo DobleTriple
	Definir n, r Como Entero

	Escribir Sin Saltar "Numero: "
	Leer n

	Si NO (n MOD 2 = 0) Entonces
		r <- n * 2
	SiNo
		r <- n * 3
	FinSi

	Escribir ""
	Escribir "Resultado: ", r
FinAlgoritmo

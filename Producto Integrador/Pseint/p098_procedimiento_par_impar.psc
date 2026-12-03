// Problema 98
// Determinar si un numero es par o impar usando un procedimiento.
// res va por referencia para que el resultado regrese al algoritmo principal.

SubProceso ParImpar(num, res Por Referencia)
	Si num MOD 2 = 0 Entonces
		res <- "PAR"
	SiNo
		res <- "IMPAR"
	FinSi
FinSubProceso

Algoritmo ProcedimientoParImpar
	Definir n Como Entero
	Definir r Como Caracter
	r <- ""

	Escribir Sin Saltar "Numero: "
	Leer n

	ParImpar(n, r)

	Escribir ""
	Escribir "Resultado: ", r
FinAlgoritmo

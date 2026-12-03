// Problema 28
// Dados dos numeros y un operador (+ - * /) devolver la operacion.
// Si el segundo numero es 0 y se divide, el resultado es 0.
Algoritmo Calculadora
	Definir n1, n2, r Como Entero
	Definir op Como Caracter
	r <- 0

	Escribir Sin Saltar "Operacion: "
	Leer op
	Escribir Sin Saltar "Numero 1: "
	Leer n1
	Escribir Sin Saltar "Numero 2: "
	Leer n2

	Si op = "+" Entonces
		r <- n1 + n2
	SiNo
		Si op = "-" Entonces
			r <- n1 - n2
		SiNo
			Si op = "*" Entonces
				r <- n1 * n2
			SiNo
				Si op = "/" Entonces
					Si n2 <> 0 Entonces
						r <- trunc(n1 / n2)
					SiNo
						r <- 0
					FinSi
				FinSi
			FinSi
		FinSi
	FinSi

	Escribir ""
	Escribir "Resultado: ", r
FinAlgoritmo

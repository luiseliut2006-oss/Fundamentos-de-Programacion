Algoritmo Programa1
	Definir N, fila, col, valor Como Entero
	Definir sumaFila, sumaColumna, sumaPrincipal, sumaSecundaria Como Entero
	Definir mayor, filaMayor, columnaMayor Como Entero

	N <- 6
	Dimension matriz[N, N]
	Definir matriz Como Entero

	Escribir "Llenado de la matriz de ", N, "x", N
	Para fila <- 0 Hasta N - 1 Hacer
		Para col <- 0 Hasta N - 1 Hacer
			Escribir Sin Saltar "Posicion [", fila, ",", col, "]: "
			Leer matriz[fila, col]
		FinPara
	FinPara

	sumaPrincipal <- 0
	sumaSecundaria <- 0
	mayor <- matriz[0, 0]
	filaMayor <- 0
	columnaMayor <- 0

	Para fila <- 0 Hasta N - 1 Hacer
		sumaFila <- 0

		Para col <- 0 Hasta N - 1 Hacer
			valor <- matriz[fila, col]
			sumaFila <- sumaFila + valor

			Si valor > mayor Entonces
				mayor <- valor
				filaMayor <- fila
				columnaMayor <- col
			FinSi
			Si fila = col Entonces
				sumaPrincipal <- sumaPrincipal + valor
			FinSi
			Si fila + col = N - 1 Entonces
				sumaSecundaria <- sumaSecundaria + valor
			FinSi
		FinPara

		Escribir "Suma fila ", fila + 1, " = ", sumaFila
	FinPara

	Para col <- 0 Hasta N - 1 Hacer
		sumaColumna <- 0
		Para fila <- 0 Hasta N - 1 Hacer
			sumaColumna <- sumaColumna + matriz[fila, col]
		FinPara
		Escribir "Suma columna ", col + 1, " = ", sumaColumna
	FinPara

	Escribir "Diagonal principal = ", sumaPrincipal
	Escribir "Diagonal secundaria = ", sumaSecundaria
	Escribir "Mayor = ", mayor
	Escribir "Posicion = (", filaMayor, ",", columnaMayor, ")"
FinAlgoritmo

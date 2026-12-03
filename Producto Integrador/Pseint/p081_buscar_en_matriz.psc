// Problema 81
// Buscar un numero en una matriz de 4x3 (busqueda secuencial).
Algoritmo BuscarEnMatriz
	Definir nb, i, j, p1, p2 Como Entero
	Definir r Como Caracter
	Definir n Como Entero
	Dimension n[4, 3]

	Para i <- 1 Hasta 4 Con Paso 1 Hacer
		Para j <- 1 Hasta 3 Con Paso 1 Hacer
			Escribir Sin Saltar "Numero (", i, ",", j, "): "
			Leer n[i, j]
		FinPara
	FinPara
	Escribir Sin Saltar "Numero a buscar: "
	Leer nb

	r <- "NO EXISTE"
	p1 <- -1
	p2 <- -1
	i <- 1
	Mientras i <= 4 Y r = "NO EXISTE" Hacer
		j <- 1
		Mientras j <= 3 Y r = "NO EXISTE" Hacer
			Si n[i, j] = nb Entonces
				r <- "SI EXISTE"
				p1 <- i
				p2 <- j
			FinSi
			j <- j + 1
		FinMientras
		i <- i + 1
	FinMientras

	Escribir ""
	Escribir "Respuesta: ", r
	Escribir "Posicion 1era Dim.: ", p1
	Escribir "Posicion 2da Dim.: ", p2
FinAlgoritmo

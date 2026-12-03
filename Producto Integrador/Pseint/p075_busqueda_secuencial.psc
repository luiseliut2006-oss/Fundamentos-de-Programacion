// Problema 75
// Buscar un numero en 7 numeros ingresados (busqueda secuencial).
// La posicion se muestra empezando en 1.
Algoritmo BusquedaSecuencial
	Definir nb, p, i Como Entero
	Definir r Como Caracter
	Definir n Como Entero
	Dimension n[7]

	Para i <- 1 Hasta 7 Con Paso 1 Hacer
		Escribir Sin Saltar "Numero ", i, ": "
		Leer n[i]
	FinPara
	Escribir Sin Saltar "Numero a buscar: "
	Leer nb

	r <- "NO EXISTE"
	p <- -1
	i <- 1
	Mientras i <= 7 Y r = "NO EXISTE" Hacer
		Si n[i] = nb Entonces
			r <- "EXISTE"
			p <- i
		FinSi
		i <- i + 1
	FinMientras

	Escribir ""
	Escribir "Respuesta: ", r
	Escribir "Posicion: ", p
FinAlgoritmo

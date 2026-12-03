// Problema 69
// Determinar cuantos numeros primos hay en los primeros N enteros positivos.
Algoritmo CantidadPrimos
	Definir n, c, i, j Como Entero
	Definir flag Como Logico
	c <- 0

	Escribir Sin Saltar "Numero: "
	Leer n

	Para i <- 2 Hasta n Con Paso 1 Hacer
		flag <- Verdadero
		j <- 2
		Mientras j <= trunc(i / 2) Y flag Hacer
			Si i MOD j = 0 Entonces
				flag <- Falso
			FinSi
			j <- j + 1
		FinMientras
		Si flag Entonces
			c <- c + 1
		FinSi
	FinPara

	Escribir ""
	Escribir "Cantidad: ", c
FinAlgoritmo

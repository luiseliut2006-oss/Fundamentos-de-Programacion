// Problema 92
// Generar un codigo con: primera letra + tercera letra + ultima letra + longitud
// ej: RICARDO -> RCO7
Algoritmo CodigoNombre
	Definir p, t, u, n, l, c Como Caracter

	Escribir Sin Saltar "Nombre: "
	Leer n

	p <- Subcadena(n, 1, 1)
	t <- Subcadena(n, 3, 3)
	u <- Subcadena(n, Longitud(n), Longitud(n))
	l <- ConvertirATexto(Longitud(n))

	c <- Concatenar(Concatenar(Concatenar(p, t), u), l)

	Escribir ""
	Escribir "Codigo: ", c
FinAlgoritmo

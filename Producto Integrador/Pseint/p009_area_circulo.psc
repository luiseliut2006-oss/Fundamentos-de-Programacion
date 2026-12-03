// Problema 9
// Area de un circulo  A = PI * r^2
// (PI ya viene definido en PSeInt)
Algoritmo AreaCirculo
	Definir a, r Como Real

	Escribir Sin Saltar "Radio: "
	Leer r

	a <- PI * r ^ 2

	Escribir ""
	Escribir "Area: ", redon(a * 10000) / 10000
FinAlgoritmo

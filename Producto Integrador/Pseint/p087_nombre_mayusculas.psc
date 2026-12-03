// Problema 87
// Ingresar nombre y apellido, y mostrarlos en mayusculas separados por una coma.
Algoritmo NombreMayusculas
	Definir nom, ape, nomape Como Caracter

	Escribir Sin Saltar "Nombre: "
	Leer nom
	Escribir Sin Saltar "Apellido: "
	Leer ape

	nomape <- Concatenar(Concatenar(Mayusculas(nom), ", "), Mayusculas(ape))

	Escribir ""
	Escribir "Nombre y Apellido: ", nomape
FinAlgoritmo

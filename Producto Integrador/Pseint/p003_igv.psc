// Problema 3
// Dado el valor de venta de un producto, hallar el IGV (19%) y el precio de venta.
Algoritmo CalculoIGV
	Definir vv, igv, pv Como Real

	Escribir Sin Saltar "Valor de venta: "
	Leer vv

	igv <- vv * 0.19
	pv <- vv + igv

	Escribir ""
	Escribir "IGV: ", igv
	Escribir "Precio de venta: ", pv
FinAlgoritmo

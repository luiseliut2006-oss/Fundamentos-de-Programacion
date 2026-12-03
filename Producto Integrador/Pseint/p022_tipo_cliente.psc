// Problema 22
// Cliente general (G) o afiliado (A), pago al contado (C) o a plazos (P).
//   G: contado 15% desc, plazos 10% recargo
//   A: contado 20% desc, plazos 5% recargo
Algoritmo TipoCliente
	Definir DESC_G, DESC_A, REC_G, REC_A, mc, m, tp Como Real
	Definir tc, fp, r Como Caracter
	DESC_G <- 0.15
	DESC_A <- 0.2
	REC_G <- 0.1
	REC_A <- 0.05

	Escribir Sin Saltar "Monto de compra: "
	Leer mc
	Escribir Sin Saltar "Tipo de cliente: "
	Leer tc
	Escribir Sin Saltar "Forma de pago: "
	Leer fp
	tc <- Mayusculas(tc)
	fp <- Mayusculas(fp)

	Si tc = "G" Entonces
		Si fp = "C" Entonces
			m <- mc * DESC_G
			tp <- mc - m
			r <- "DESCUENTO 15%"
		SiNo
			m <- mc * REC_G
			tp <- mc + m
			r <- "RECARGO 10%"
		FinSi
	SiNo
		Si fp = "C" Entonces
			m <- mc * DESC_A
			tp <- mc - m
			r <- "DESCUENTO 20%"
		SiNo
			m <- mc * REC_A
			tp <- mc + m
			r <- "RECARGO 5%"
		FinSi
	FinSi

	Escribir ""
	Escribir r, ": ", m
	Escribir "Total a pagar: ", tp
FinAlgoritmo

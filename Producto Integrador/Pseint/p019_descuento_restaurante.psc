// Problema 19
// Descuento del 10% hasta S/.100 y 20% para consumos mayores. IGV del 19%.
Algoritmo DescuentoRestaurante
	Definir D1, D2, IGV, c, m_d, m_igv, p Como Real
	D1 <- 0.1
	D2 <- 0.2
	IGV <- 0.19

	Escribir Sin Saltar "Consumo: "
	Leer c

	Si c <= 100 Entonces
		m_d <- c * D1
	SiNo
		m_d <- c * D2
	FinSi

	m_igv <- (c - m_d) * IGV
	p <- c - m_d + m_igv

	Escribir ""
	Escribir "Monto descuento: ", m_d
	Escribir "Impuesto IGV: ", m_igv
	Escribir "Importe a pagar: ", p
FinAlgoritmo

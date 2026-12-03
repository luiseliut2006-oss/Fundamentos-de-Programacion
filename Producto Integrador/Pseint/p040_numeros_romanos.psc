// Problema 40
// Convertir a numeros romanos, numeros menores a 4000.
Algoritmo NumerosRomanos
	Definir n, u, d, c, m Como Entero
	Definir r Como Caracter
	r <- ""

	Escribir Sin Saltar "Numero: "
	Leer n

	Si n <= 3999 Entonces
		u <- n MOD 10
		n <- trunc(n / 10)
		d <- n MOD 10
		n <- trunc(n / 10)
		c <- n MOD 10
		n <- trunc(n / 10)
		m <- n MOD 10

		Segun m Hacer
			1:
				r <- "M"
			2:
				r <- "MM"
			3:
				r <- "MMM"
		FinSegun

		Segun c Hacer
			1:
				r <- Concatenar(r, "C")
			2:
				r <- Concatenar(r, "CC")
			3:
				r <- Concatenar(r, "CCC")
			4:
				r <- Concatenar(r, "CD")
			5:
				r <- Concatenar(r, "D")
			6:
				r <- Concatenar(r, "DC")
			7:
				r <- Concatenar(r, "DCC")
			8:
				r <- Concatenar(r, "DCCC")
			9:
				r <- Concatenar(r, "CM")
		FinSegun

		Segun d Hacer
			1:
				r <- Concatenar(r, "X")
			2:
				r <- Concatenar(r, "XX")
			3:
				r <- Concatenar(r, "XXX")
			4:
				r <- Concatenar(r, "XL")
			5:
				r <- Concatenar(r, "L")
			6:
				r <- Concatenar(r, "LX")
			7:
				r <- Concatenar(r, "LXX")
			8:
				r <- Concatenar(r, "LXXX")
			9:
				r <- Concatenar(r, "XC")
		FinSegun

		Segun u Hacer
			1:
				r <- Concatenar(r, "I")
			2:
				r <- Concatenar(r, "II")
			3:
				r <- Concatenar(r, "III")
			4:
				r <- Concatenar(r, "IV")
			5:
				r <- Concatenar(r, "V")
			6:
				r <- Concatenar(r, "VI")
			7:
				r <- Concatenar(r, "VII")
			8:
				r <- Concatenar(r, "VIII")
			9:
				r <- Concatenar(r, "IX")
		FinSegun
	FinSi

	Escribir ""
	Escribir "Romano: ", r
FinAlgoritmo

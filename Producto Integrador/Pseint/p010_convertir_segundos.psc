// Problema 10
// Convertir una cantidad de segundos en horas, minutos y segundos.
Algoritmo ConvertirSegundos
	Definir HORA, MINUTO, t, h, m, s Como Entero
	HORA <- 3600
	MINUTO <- 60

	Escribir Sin Saltar "Tiempo en segundos: "
	Leer t

	h <- trunc(t / HORA)
	t <- t MOD HORA
	m <- trunc(t / MINUTO)
	s <- t MOD MINUTO

	Escribir ""
	Escribir "Hora: ", h
	Escribir "Minuto: ", m
	Escribir "Segundo: ", s
FinAlgoritmo

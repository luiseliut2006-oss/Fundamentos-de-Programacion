# Problema 10
# Convertir una cantidad de segundos en horas, minutos y segundos.

HORA = 3600
MINUTO = 60

t = int(input("Tiempo en segundos: "))

h = t // HORA
t = t % HORA
m = t // MINUTO
s = t % MINUTO

print()
print("Hora:", h)
print("Minuto:", m)
print("Segundo:", s)

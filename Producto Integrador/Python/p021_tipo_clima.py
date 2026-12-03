# Problema 21
# Segun la temperatura obtener el tipo de clima.

t = int(input("Temperatura: "))

if t < 10:
    c = "FRIO"
elif t >= 10 and t <= 20:
    c = "NUBLADO"
elif t >= 21 and t <= 30:
    c = "CALOR"
else:
    c = "TROPICAL"

print()
print("Clima:", c)

# Problema 66
# Cuantos multiplos de M hay en un rango

ni = int(input("Num. Inicial: "))
nf = int(input("Num. Final: "))
nm = int(input("Num. Multiplo: "))
c = 0

for i in range(ni, nf + 1):
    if i % nm == 0:
        c += 1

print()
print("Cantidad:", c)

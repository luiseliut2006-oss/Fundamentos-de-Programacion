# Problema 42
# Dado un rango, cuantos enteros hay dentro (sin contar los extremos)

ni = int(input("Num. Inicial: "))
nf = int(input("Num. Final: "))
c = 0

i = ni + 1
while i < nf:
    c += 1
    i += 1

print()
print("Cantidad:", c)

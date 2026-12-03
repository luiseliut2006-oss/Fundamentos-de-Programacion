# Problema 57
# Cantidad de enteros dentro de un rango (con para)

ni = int(input("Num. Inicial: "))
nf = int(input("Num. Final: "))
c = 0

ni = ni + 1
nf = nf - 1
for i in range(ni, nf + 1):
    c += 1

print()
print("Cantidad:", c)

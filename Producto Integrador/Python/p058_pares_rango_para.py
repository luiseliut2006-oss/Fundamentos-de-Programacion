# Problema 58
# Cantidad de pares dentro de un rango (con para)

ni = int(input("Num. Inicial: "))
nf = int(input("Num. Final: "))
cp = 0

ni = ni + 1
nf = nf - 1
for i in range(ni, nf + 1):
    if i % 2 == 0:
        cp += 1

print()
print("Cant. Pares:", cp)

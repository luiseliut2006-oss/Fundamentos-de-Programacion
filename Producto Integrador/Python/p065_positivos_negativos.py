# Problema 65
# En un rango, cuantos positivos y cuantos negativos hay (el 0 no cuenta)

ni = int(input("Num. Inicial: "))
nf = int(input("Num. Final: "))
cp = 0
cn = 0

for i in range(ni, nf + 1):
    if i != 0:
        if i < 0:
            cn += 1
        else:
            cp += 1

print()
print("Cant. Positivo:", cp)
print("Cant. Negativo:", cn)

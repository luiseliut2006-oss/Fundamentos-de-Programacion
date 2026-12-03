# Problema 43
# Dado un rango, cuantos numeros pares contiene

ni = int(input("Num. Inicial: "))
nf = int(input("Num. Final: "))
cp = 0

i = ni + 1
while i < nf:
    if i % 2 == 0:
        cp += 1
    i += 1

print()
print("Cant. Pares:", cp)

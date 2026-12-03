# Problema 77
# Ordenar 4 numeros con el metodo burbuja (intercambio).

n = [0] * 4

for i in range(4):
    n[i] = int(input(f"Numero {i + 1}: "))

LI = 0
LS = len(n) - 1
for i in range(LI, LS):
    for j in range(LI, LS):
        if n[j] > n[j + 1]:
            tmp = n[j]
            n[j] = n[j + 1]
            n[j + 1] = tmp

print()
print("Ordenado")
for i in range(4):
    print(f"Numero {i + 1}: {n[i]}")

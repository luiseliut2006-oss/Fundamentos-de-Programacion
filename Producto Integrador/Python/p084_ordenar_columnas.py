# Problema 84
# Matriz de 3x2, ordenar los numeros de cada columna.

n = [[0] * 2 for _ in range(3)]

for i in range(3):
    for j in range(2):
        n[i][j] = int(input(f"Numero ({i},{j}): "))

LS = 2
for i in range(LS):
    for j in range(LS):
        # columna 0
        if n[j][0] > n[j + 1][0]:
            tmp = n[j][0]
            n[j][0] = n[j + 1][0]
            n[j + 1][0] = tmp
        # columna 1
        if n[j][1] > n[j + 1][1]:
            tmp = n[j][1]
            n[j][1] = n[j + 1][1]
            n[j + 1][1] = tmp

print()
print("Ordenado por columnas")
for i in range(3):
    for j in range(2):
        print(f"Numero ({i},{j}): {n[i][j]}")

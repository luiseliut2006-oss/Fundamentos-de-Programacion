# Problema 85
# Matriz de 3x3, obtener los numeros ordenados.
# Paso la matriz a un vector, lo ordeno con burbuja y lo regreso a la matriz.

n = [[0] * 3 for _ in range(3)]
o = [0] * 9

for i in range(3):
    for j in range(3):
        n[i][j] = int(input(f"Numero ({i},{j}): "))

x = 0
for i in range(3):
    for j in range(3):
        o[x] = n[i][j]
        x += 1

LS = len(o) - 1
for i in range(LS):
    for j in range(LS):
        if o[j] > o[j + 1]:
            tmp = o[j + 1]
            o[j + 1] = o[j]
            o[j] = tmp

x = 0
for i in range(3):
    for j in range(3):
        n[i][j] = o[x]
        x += 1

print()
print("Ordenado")
for i in range(3):
    for j in range(3):
        print(f"Numero ({i},{j}): {n[i][j]}")

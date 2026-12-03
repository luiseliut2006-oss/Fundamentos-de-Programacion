# Problema 78
# Matriz de 3x2, obtener la suma de todos los numeros.

n = [[0] * 2 for _ in range(3)]
s = 0

for i in range(3):
    for j in range(2):
        n[i][j] = int(input(f"Numero ({i},{j}): "))

for i in range(3):
    for j in range(2):
        s += n[i][j]

print()
print("Suma:", s)

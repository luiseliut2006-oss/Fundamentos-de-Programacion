# Problema 83
# Matriz de 3x2, obtener el numero mayor.

n = [[0] * 2 for _ in range(3)]

for i in range(3):
    for j in range(2):
        n[i][j] = int(input(f"Numero ({i},{j}): "))

m = n[0][0]
for i in range(3):
    for j in range(2):
        if n[i][j] > m:
            m = n[i][j]

print()
print("Mayor:", m)

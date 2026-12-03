# Problema 80
# Matriz de 3x2, cantidad de pares e impares.

n = [[0] * 2 for _ in range(3)]
cp = 0
ci = 0

for i in range(3):
    for j in range(2):
        n[i][j] = int(input(f"Numero ({i},{j}): "))

for i in range(3):
    for j in range(2):
        if n[i][j] % 2 == 0:
            cp += 1
        else:
            ci += 1

print()
print("Cant. Pares:", cp)
print("Cant. Impares:", ci)

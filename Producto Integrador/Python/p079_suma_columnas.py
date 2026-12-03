# Problema 79
# Matriz de 4x3, obtener la suma de cada columna.

n = [[0] * 3 for _ in range(4)]
s0 = s1 = s2 = 0

for i in range(4):
    for j in range(3):
        n[i][j] = int(input(f"Numero ({i},{j}): "))

for i in range(4):
    s0 += n[i][0]
    s1 += n[i][1]
    s2 += n[i][2]

print()
print("Suma Col. 0:", s0)
print("Suma Col. 1:", s1)
print("Suma Col. 2:", s2)

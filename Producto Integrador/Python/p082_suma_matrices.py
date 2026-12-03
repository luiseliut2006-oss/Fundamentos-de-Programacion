# Problema 82
# Sumar la matriz A (2x2) con la matriz B (2x2)

a = [[0] * 2 for _ in range(2)]
b = [[0] * 2 for _ in range(2)]
c = [[0] * 2 for _ in range(2)]

print("Arreglo A:")
print("===========")
for i in range(2):
    for j in range(2):
        a[i][j] = int(input(f"Numero ({i},{j}): "))

print()
print("Arreglo B:")
print("===========")
for i in range(2):
    for j in range(2):
        b[i][j] = int(input(f"Numero ({i},{j}): "))

for i in range(2):
    for j in range(2):
        c[i][j] = a[i][j] + b[i][j]

print()
print("Arreglo C:")
print("===========")
for i in range(2):
    for j in range(2):
        print(f"Numero ({i},{j}): {c[i][j]}")

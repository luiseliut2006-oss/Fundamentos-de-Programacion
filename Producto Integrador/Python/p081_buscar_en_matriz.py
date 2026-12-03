# Problema 81
# Buscar un numero en una matriz de 4x3 (busqueda secuencial)

n = [[0] * 3 for _ in range(4)]

for i in range(4):
    for j in range(3):
        n[i][j] = int(input(f"Numero ({i},{j}): "))
nb = int(input("Numero a buscar: "))

r = "NO EXISTE"
p1 = -1
p2 = -1
for i in range(4):
    for j in range(3):
        if n[i][j] == nb:
            r = "SI EXISTE"
            p1 = i
            p2 = j
            break
    if r == "SI EXISTE":
        break

print()
print("Respuesta:", r)
print("Posicion 1era Dim.:", p1)
print("Posicion 2da Dim.:", p2)

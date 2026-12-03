# Problema 76
# Vector A de 4 y vector B de 4, cuantos numeros de A estan en B.

a = [0] * 4
b = [0] * 4
c = 0

print("Arreglo A")
print("==========")
for i in range(4):
    a[i] = int(input(f"Numero {i + 1}: "))

print()
print("Arreglo B")
print("==========")
for i in range(4):
    b[i] = int(input(f"Numero {i + 1}: "))

for i in range(4):
    for j in range(4):
        if a[i] == b[j]:
            c += 1

print()
print("Cantidad:", c)

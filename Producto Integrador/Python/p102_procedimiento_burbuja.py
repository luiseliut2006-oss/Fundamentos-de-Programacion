# Problema 102
# Ordenar 4 numeros con burbuja usando un procedimiento.
# La lista se pasa por referencia, asi que se ordena la original.


def ordenar(n):
    LI = 0
    LS = 3
    for i in range(LI, LS):
        for j in range(LI, LS):
            if n[j] > n[j + 1]:
                tmp = n[j]
                n[j] = n[j + 1]
                n[j + 1] = tmp


n = [0] * 4
for i in range(4):
    n[i] = int(input(f"Numero {i + 1}: "))

ordenar(n)

print()
print("Ordenado")
for i in range(4):
    print(f"Numero {i + 1}: {n[i]}")

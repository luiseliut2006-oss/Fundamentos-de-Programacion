# Problema 101
# Suma de 5 numeros de un arreglo usando una funcion.


def sumar(num):
    s = 0
    for i in range(5):
        s += num[i]
    return s


n = [0] * 5
for i in range(5):
    n[i] = int(input(f"Numero {i + 1}: "))

s = sumar(n)

print()
print("Suma:", s)

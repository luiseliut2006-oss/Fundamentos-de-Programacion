# Problema 61
# Cuadrado de un numero con N^2 = 1 + 3 + 5 + ... + (2N - 1)

n = int(input("Numero: "))
c = 0

for i in range(1, n + 1):
    c = c + (2 * i - 1)

print()
print("Cuadrado:", c)

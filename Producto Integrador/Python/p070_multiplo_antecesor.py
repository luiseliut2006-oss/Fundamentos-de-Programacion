# Problema 70
# Multiplo de D anterior a N  (N=21, D=3 -> 18)

n = int(input("Numero: "))
d = int(input("Divisor: "))
r = 0

for i in range(n - 1, 0, -1):
    if i % d == 0:
        r = i
        break

print()
print("Respuesta:", r)

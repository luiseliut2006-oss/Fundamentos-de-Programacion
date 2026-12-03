# Problema 60
# Suma de pares e impares de los primeros N enteros positivos

n = int(input("Numero: "))
sp = 0
si = 0

for i in range(1, n + 1, 2):
    si += i

for i in range(2, n + 1, 2):
    sp += i

print()
print("Suma pares:", sp)
print("Suma impares:", si)

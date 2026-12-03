# Problema 51
# Cociente y residuo usando restas sucesivas

n = int(input("Numerador: "))
d = int(input("Denominador: "))
c = 0

while n >= d:
    n -= d
    c += 1

r = n

print()
print("Cociente:", c)
print("Residuo:", r)

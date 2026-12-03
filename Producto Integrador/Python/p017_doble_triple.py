# Problema 17
# Devolver el doble si el numero no es par, si es par el triple.

n = int(input("Numero: "))

if not (n % 2 == 0):
    r = n * 2
else:
    r = n * 3

print()
print("Resultado:", r)

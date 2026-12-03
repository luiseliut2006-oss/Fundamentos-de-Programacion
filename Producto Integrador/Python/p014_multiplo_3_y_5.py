# Problema 14
# Determinar si un numero es multiplo de 3 y 5.

n = int(input("Numero: "))

if n % 3 == 0 and n % 5 == 0:
    r = "SI ES MULTIPLO DE 3 Y 5"
else:
    r = "NO ES MULTIPLO DE 3 Y 5"

print()
print("Resultado:", r)

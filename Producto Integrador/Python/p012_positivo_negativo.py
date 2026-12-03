# Problema 12
# Determinar si un numero entero es positivo, negativo o neutro.

n = int(input("Numero: "))

if n > 0:
    r = "POSITIVO"
if n < 0:
    r = "NEGATIVO"
if n == 0:
    r = "NEUTRO"

print()
print("Resultado:", r)

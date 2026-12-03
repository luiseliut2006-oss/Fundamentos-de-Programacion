# Problema 55
# Convertir un numero en base 10 a otra base menor que 10

n = int(input("Numero Base 10: "))
b = int(input("Convertir a base: "))
r = 0
p = 1

# cada residuo lo pongo en su lugar (unidades, decenas, centenas...)
# asi no se pierden los ceros, por ejemplo 10 en base 2 = 1010
while n > 0:
    d = n % b
    n //= b
    r = r + d * p
    p = p * 10

print()
print("Resultado:", r)

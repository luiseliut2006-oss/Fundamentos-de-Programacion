# Problema 46
# Cantidad de digitos pares de un numero

n = int(input("Numero: "))
c = 0

while n > 0:
    d = n % 10
    if d % 2 == 0:
        c += 1
    n //= 10

print()
print("Cant. Digitos pares:", c)

# Problema 45
# Dado un numero, cuantos digitos tiene

n = int(input("Numero: "))
c = 0

while n > 0:
    n = n // 10
    c += 1

print()
print("Cant. Digitos:", c)

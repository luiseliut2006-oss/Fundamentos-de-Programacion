# Problema 47
# Devolver el digito mayor de un numero

n = int(input("Numero: "))
m = 0

while n > 0:
    d = n % 10
    if d > m:
        m = d
    n //= 10

print()
print("Digito mayor:", m)

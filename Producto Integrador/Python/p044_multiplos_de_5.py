# Problema 44
# Cantidad de multiplos de 5 en los primeros N numeros

n = int(input("Numero: "))
c = 0

i = 1
while i <= n:
    if i % 5 == 0:
        c += 1
    i += 1

print()
print("Cantidad:", c)

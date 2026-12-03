# Problema 59
# Cantidad de multiplos de 5 en los primeros N numeros (saltando de 5 en 5)

n = int(input("Numero: "))
c = 0

for i in range(5, n + 1, 5):
    c += 1

print()
print("Cantidad:", c)

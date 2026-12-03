# Problema 93
# Cuantas veces se repite una letra en una frase.

f = input("Frase: ")
l = input("Letra: ")
c = 0

for i in range(len(f)):
    if f[i].upper() == l[0].upper():
        c += 1

print()
print("Cantidad:", c)

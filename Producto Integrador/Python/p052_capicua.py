# Problema 52
# Ver si un numero es capicua (se lee igual al reves)

n = int(input("Numero: "))
i = 0

t = n
while t > 0:
    d = t % 10
    t = t // 10
    i = i * 10 + d

if n == i:
    r = "ES CAPICUA"
else:
    r = "NO ES CAPICUA"

print()
print("Resultado:", r)

# Problema 64
# Suma de la serie 1/2 + 2/3 + 3/4 + ... hasta N

n = int(input("Numero: "))
s = 0.0

for i in range(1, n):
    s = s + (i / (i + 1))

print()
print("Suma:", round(s, 4))

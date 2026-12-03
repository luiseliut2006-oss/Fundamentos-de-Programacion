# Problema 56
# Suma de los primeros N numeros naturales (con para)

n = int(input("Numero: "))
s = 0

for i in range(1, n + 1):
    s = s + i

print()
print("Suma:", s)

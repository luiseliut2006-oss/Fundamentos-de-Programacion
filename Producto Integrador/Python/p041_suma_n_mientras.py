# Problema 41
# Suma de los primeros N numeros naturales (con mientras)

n = int(input("Numero: "))
s = 0

i = 1
while i <= n:
    s = s + i
    i = i + 1

print()
print("Suma:", s)

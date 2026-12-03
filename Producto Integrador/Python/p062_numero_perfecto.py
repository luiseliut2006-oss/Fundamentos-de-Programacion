# Problema 62
# Numero perfecto: la suma de sus divisores es igual al numero (ej: 6 = 1+2+3)

n = int(input("Numero: "))
s = 0

for i in range(1, n // 2 + 1):
    if n % i == 0:
        s += i

if n == s:
    r = "PERFECTO"
else:
    r = "NO ES PERFECTO"

print()
print("Resultado:", r)

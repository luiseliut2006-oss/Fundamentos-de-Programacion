# Problema 50
# Numero cubo perfecto (armstrong): la suma de los cubos de sus digitos da el numero
# ej: 153 = 1 + 125 + 27

n = int(input("Numero: "))
s = 0

t = n
while t > 0:
    d = t % 10
    t //= 10
    s = s + d ** 3

if n == s:
    r = "CUBO PERFECTO"
else:
    r = "NO ES CUBO PERFECTO"

print()
print("Resultado:", r)

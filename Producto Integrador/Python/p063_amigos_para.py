# Problema 63
# Numeros amigos pero ahora con para

n1 = int(input("Numero 1: "))
n2 = int(input("Numero 2: "))
s1 = 0
s2 = 0

for i in range(1, n1 // 2 + 1):
    if n1 % i == 0:
        s1 += i

for i in range(1, n2 // 2 + 1):
    if n2 % i == 0:
        s2 += i

if n1 == s2 and n2 == s1:
    r = "SON AMIGOS"
else:
    r = "NO SON AMIGOS"

print()
print("Resultado:", r)

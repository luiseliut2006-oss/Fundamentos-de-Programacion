# Problema 53
# Ver si un numero es primo (con mientras)

n = int(input("Numero: "))

flag = True
i = 2
while i <= n // 2:
    if n % i == 0:
        flag = False
        break
    i += 1

if flag:
    r = "ES PRIMO"
else:
    r = "NO ES PRIMO"

print()
print("Respuesta:", r)

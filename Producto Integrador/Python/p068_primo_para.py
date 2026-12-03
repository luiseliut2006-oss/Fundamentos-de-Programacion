# Problema 68
# Ver si un numero es primo (con para)

n = int(input("Numero: "))

flag = True
for i in range(2, n // 2 + 1):
    if n % i == 0:
        flag = False
        break

if flag:
    r = "ES PRIMO"
else:
    r = "NO ES PRIMO"

print()
print("Respuesta:", r)

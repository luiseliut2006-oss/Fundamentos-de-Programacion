# Problema 54
# Dado un numero y una base, ver si el numero pertenece a esa base
# (todos sus digitos tienen que ser menores que la base)

n = int(input("Numero: "))
b = int(input("Base: "))

flag = True
while n > 0:
    d = n % 10
    n //= 10
    if d >= b:
        flag = False
        break

if flag:
    r = "BASE CORRECTA"
else:
    r = "BASE INCORRECTA"

print()
print("Resultado:", r)

# Problema 6
# Dado un numero de 5 digitos, devolver el numero en orden inverso.
# Lo hice igual que en el libro, sacando digito por digito sin ciclos.

n = int(input("Numero: "))

r = n % 10
n = n // 10
ni = r * 10

r = n % 10
n = n // 10
ni = (ni + r) * 10

r = n % 10
n = n // 10
ni = (ni + r) * 10

r = n % 10
n = n // 10
ni = (ni + r) * 10

ni = ni + n

print()
print("Inverso:", ni)

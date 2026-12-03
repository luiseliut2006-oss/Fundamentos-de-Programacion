# Problema 99
# Cantidad de digitos de un numero con una funcion.


def cantidad_digitos(num):
    c = 0
    while num > 0:
        num = num // 10
        c += 1
    return c


n = int(input("Numero: "))

c = cantidad_digitos(n)

print()
print("Cant. Digitos:", c)

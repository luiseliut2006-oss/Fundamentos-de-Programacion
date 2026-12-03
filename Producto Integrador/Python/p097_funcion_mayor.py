# Problema 97
# Devolver el mayor de dos numeros diferentes usando una funcion.


def mayor(n1, n2):
    m = 0
    if n1 > n2:
        m = n1
    if n2 > n1:
        m = n2
    return m


n1 = int(input("Numero 1: "))
n2 = int(input("Numero 2: "))

m = mayor(n1, n2)

print()
print("Mayor:", m)

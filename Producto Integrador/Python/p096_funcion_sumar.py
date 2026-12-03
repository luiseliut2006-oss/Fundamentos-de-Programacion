# Problema 96
# Hallar la suma de dos numeros usando una funcion.


def sumar(num1, num2):
    s = num1 + num2
    return s


n1 = int(input("Numero 1: "))
n2 = int(input("Numero 2: "))

s = sumar(n1, n2)

print()
print("Suma:", s)

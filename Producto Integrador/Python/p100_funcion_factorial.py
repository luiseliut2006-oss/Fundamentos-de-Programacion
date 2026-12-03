# Problema 100
# Factorial de un numero con una funcion.


def factorial(num):
    f = 1
    for i in range(1, num + 1):
        f *= i
    return f


n = int(input("Numero: "))

f = factorial(n)

print()
print("Factorial:", f)

# Problema 28
# Dos numeros y un operador (+ - * /). Si se divide entre 0 el resultado es 0.

op = input("Operacion: ")
n1 = int(input("Numero 1: "))
n2 = int(input("Numero 2: "))
r = 0

if op == "+":
    r = n1 + n2
elif op == "-":
    r = n1 - n2
elif op == "*":
    r = n1 * n2
elif op == "/":
    if n2 != 0:
        r = n1 // n2
    else:
        r = 0

print()
print("Resultado:", r)

# Problema 16
# Dados tres numeros enteros, devolver el mayor.

n1 = int(input("Numero 1: "))
n2 = int(input("Numero 2: "))
n3 = int(input("Numero 3: "))

if n1 > n2:
    if n1 > n3:
        m = n1
    else:
        m = n3
else:
    if n2 > n3:
        m = n2
    else:
        m = n3

print()
print("Mayor:", m)

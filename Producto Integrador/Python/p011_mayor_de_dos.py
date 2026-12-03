# Problema 11
# Dados dos numeros enteros diferentes, devolver el mayor.

n1 = int(input("Numero 1: "))
n2 = int(input("Numero 2: "))
m = 0

if n1 > n2:
    m = n1
if n2 > n1:
    m = n2

print()
print("Mayor:", m)

# Problema 67
# Factorial de un numero  (3! = 1 x 2 x 3 = 6)

n = int(input("Numero: "))

f = 1
for i in range(1, n + 1):
    f *= i

print()
print("Factorial:", f)

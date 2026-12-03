# Problema 73
# Dados 5 numeros y un divisor, cuantos son multiplos del divisor.

n = [0] * 5
c = 0

for i in range(5):
    n[i] = int(input(f"Numero {i + 1}: "))
d = int(input("Divisor: "))

for i in range(5):
    if n[i] % d == 0:
        c += 1

print()
print("Cantidad:", c)

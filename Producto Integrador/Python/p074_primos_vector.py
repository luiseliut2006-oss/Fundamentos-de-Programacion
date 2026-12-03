# Problema 74
# Dados 5 numeros, cuantos son primos.

n = [0] * 5
c = 0

for i in range(5):
    n[i] = int(input(f"Numero {i + 1}: "))

for i in range(5):
    flag = True
    for j in range(2, n[i] // 2 + 1):
        if n[i] % j == 0:
            flag = False
            break
    if flag:
        c += 1

print()
print("Cantidad:", c)

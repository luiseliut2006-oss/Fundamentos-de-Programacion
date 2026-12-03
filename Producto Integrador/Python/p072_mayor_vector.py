# Problema 72
# Dados 5 numeros, obtener el mayor.

n = [0] * 5
m = 0

for i in range(5):
    n[i] = int(input(f"Numero {i + 1}: "))

for i in range(5):
    if n[i] > m:
        m = n[i]

print()
print("Mayor:", m)

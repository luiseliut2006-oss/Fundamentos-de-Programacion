# Problema 71
# Dados 5 numeros (en un arreglo), obtener la suma.

n = [0] * 5
s = 0

for i in range(5):
    n[i] = int(input(f"Numero {i + 1}: "))

for i in range(5):
    s += n[i]

print()
print("Suma:", s)

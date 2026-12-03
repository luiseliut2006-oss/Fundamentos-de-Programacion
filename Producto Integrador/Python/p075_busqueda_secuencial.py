# Problema 75
# Buscar un numero en 7 numeros ingresados (busqueda secuencial),
# decir si existe y en que posicion.

n = [0] * 7

for i in range(7):
    n[i] = int(input(f"Numero {i + 1}: "))
nb = int(input("Numero a buscar: "))

r = "NO EXISTE"
p = -1
for i in range(7):
    if n[i] == nb:
        r = "EXISTE"
        p = i
        break

print()
print("Respuesta:", r)
print("Posicion:", p)

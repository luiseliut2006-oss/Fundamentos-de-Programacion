# Problema 18
# Dados 3 numeros, devolverlos en orden ascendente.

n1 = int(input("Numero 1: "))
n2 = int(input("Numero 2: "))
n3 = int(input("Numero 3: "))

if n1 > n2 and n1 > n3:
    mayor = n1
elif n2 > n1 and n2 > n3:
    mayor = n2
else:
    mayor = n3

if n1 < n2 and n1 < n3:
    menor = n1
elif n2 < n1 and n2 < n3:
    menor = n2
else:
    menor = n3

# el de en medio sale restando
inter = (n1 + n2 + n3) - (mayor + menor)

print()
print("Mayor:", mayor)
print("Intermedio:", inter)
print("Menor:", menor)

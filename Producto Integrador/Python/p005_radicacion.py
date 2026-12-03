# Problema 5
# Hallar la raiz n-esima de a (a y n enteros positivos).

a = int(input("a: "))
n = int(input("n: "))

# le sumo un poquito por si la potencia da 3.9999999 en vez de 4
r = int(a ** (1 / n) + 0.0000001)

print()
print("Radicacion:", r)

# Problema 92
# Generar un codigo con: primera letra + tercera letra + ultima letra + longitud
# ej: RICARDO -> RCO7

n = input("Nombre: ")

p = n[0]
t = n[2]
u = n[len(n) - 1]
l = str(len(n))

c = p + t + u + l

print()
print("Codigo:", c)

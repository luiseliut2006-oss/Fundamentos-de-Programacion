# Problema 8
# Interes compuesto:  M = (1 + r%)^t * C   ,   I = M - C

c = float(input("Capital: "))
r = float(input("Tasa de interes: "))
t = float(input("Tiempo: "))

m = (1 + r / 100) ** t * c
i = m - c

print()
print("Interes:", round(i, 2))
print("Monto:", round(m, 2))

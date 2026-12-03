# Problema 24
# Raices reales de ax^2 + bx + c = 0

a = float(input("a: "))
b = float(input("b: "))
c = float(input("c: "))

d = b ** 2 - 4 * a * c   # discriminante

if a != 0 and d >= 0:
    x1 = (-b + d ** 0.5) / (2 * a)
    x2 = (-b - d ** 0.5) / (2 * a)
else:
    x1 = 0
    x2 = 0

print()
print("x1:", x1)
print("x2:", x2)

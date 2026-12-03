# Problema 23
# Resolver ax + b = 0  (si a es 0 no es de primer grado)

a = float(input("a: "))
b = float(input("b: "))

if a != 0:
    x = -b / a
else:
    x = 0

print()
print("x:", x)

# Problema 31
# Nota promedio -> categoria

p = int(input("Promedio: "))
c = ""

if p >= 0 and p <= 5:
    c = "PESIMO"
elif p >= 6 and p <= 10:
    c = "MALO"
elif p >= 11 and p <= 14:
    c = "REGULAR"
elif p >= 15 and p <= 17:
    c = "BUENO"
elif p >= 18 and p <= 20:
    c = "EXCELENTE"

print()
print("Categoria:", c)

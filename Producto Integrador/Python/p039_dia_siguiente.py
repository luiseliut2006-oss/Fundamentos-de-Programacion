# Problema 39
# Dada una fecha valida, hallar la fecha del dia siguiente.

d = int(input("Dia: "))
m = int(input("Mes: "))
a = int(input("Año: "))
dmax = 0

match m:
    case 1 | 3 | 5 | 7 | 8 | 10 | 12:
        dmax = 31
    case 4 | 6 | 9 | 11:
        dmax = 30
    case 2:
        if a % 4 == 0 and (not (a % 100 == 0) or a % 400 == 0):
            dmax = 29
        else:
            dmax = 28

d = d + 1
if d > dmax:
    d = 1
    m += 1
    if m == 13:
        m = 1
        a += 1

print()
print("Dia:", d)
print("Mes:", m)
print("Año:", a)

# Problema 38
# Dado dia, mes y año, ver si la fecha es correcta (considerando bisiestos).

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

if (d > 0 and d <= dmax) and (m > 0 and m < 13) and a > 0:
    r = "CORRECTO"
else:
    r = "INCORRECTO"

print()
print("Respuesta:", r)

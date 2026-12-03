# Problema 35
# Dado el mes y el año, decir el nombre del mes y cuantos dias tiene.

m = int(input("Mes: "))
a = int(input("Año: "))
d = 0
ml = ""

match m:
    case 1:
        d = 31
        ml = "ENERO"
    case 2:
        # bisiesto: multiplo de 4 pero no de 100, o multiplo de 400
        if a % 4 == 0 and (a % 100 != 0 or a % 400 == 0):
            d = 29
        else:
            d = 28
        ml = "FEBRERO"
    case 3:
        d = 31
        ml = "MARZO"
    case 4:
        d = 30
        ml = "ABRIL"
    case 5:
        d = 31
        ml = "MAYO"
    case 6:
        d = 30
        ml = "JUNIO"
    case 7:
        d = 31
        ml = "JULIO"
    case 8:
        d = 31
        ml = "AGOSTO"
    case 9:
        d = 30
        ml = "SEPTIEMBRE"
    case 10:
        d = 31
        ml = "OCTUBRE"
    case 11:
        d = 30
        ml = "NOVIEMBRE"
    case 12:
        d = 31
        ml = "DICIEMBRE"

print()
print("Mes:", ml)
print("Dias:", d)

# Problema 32
# Dia y mes -> estacion del año
#   Verano: 21 dic - 20 mar, Otoño: 21 mar - 21 jun
#   Invierno: 22 jun - 22 sep, Primavera: 23 sep - 20 dic

d = int(input("Dia: "))
m = int(input("Mes: "))
e = ""

match m:
    case 1 | 2 | 3:
        e = "VERANO"
        if m == 3 and d > 20:
            e = "OTOÑO"
    case 4 | 5 | 6:
        e = "OTOÑO"
        if m == 6 and d > 21:
            e = "INVIERNO"
    case 7 | 8 | 9:
        e = "INVIERNO"
        if m == 9 and d > 22:
            e = "PRIMAVERA"
    case 10 | 11 | 12:
        e = "PRIMAVERA"
        if m == 12 and d > 20:
            e = "VERANO"

print()
print("Estacion:", e)

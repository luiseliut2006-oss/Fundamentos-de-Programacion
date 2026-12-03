# Problema 30
# Numero de mes -> estacion del año

m = int(input("Mes: "))
e = ""

match m:
    case 1 | 2 | 3:
        e = "VERANO"
    case 4 | 5 | 6:
        e = "OTOÑO"
    case 7 | 8 | 9:
        e = "INVIERNO"
    case 10 | 11 | 12:
        e = "PRIMAVERA"

print()
print("Estacion:", e)

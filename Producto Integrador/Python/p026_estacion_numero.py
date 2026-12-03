# Problema 26
# Numero del 1 al 4 -> estacion del año

n = int(input("Numero: "))
e = ""

match n:
    case 1:
        e = "VERANO"
    case 2:
        e = "OTOÑO"
    case 3:
        e = "INVIERNO"
    case 4:
        e = "PRIMAVERA"

print()
print("Estacion:", e)

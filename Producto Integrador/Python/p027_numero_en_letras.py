# Problema 27
# Numero de un digito (0 a 9) en letras.

n = int(input("Numero: "))
l = ""

match n:
    case 0:
        l = "CERO"
    case 1:
        l = "UNO"
    case 2:
        l = "DOS"
    case 3:
        l = "TRES"
    case 4:
        l = "CUATRO"
    case 5:
        l = "CINCO"
    case 6:
        l = "SEIS"
    case 7:
        l = "SIETE"
    case 8:
        l = "OCHO"
    case 9:
        l = "NUEVE"

print()
print("Letra:", l)

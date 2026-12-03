# Problema 40
# Convertir a romanos numeros menores a 4000.

n = int(input("Numero: "))
r = ""

if n <= 3999:
    u = n % 10
    n = n // 10
    d = n % 10
    n = n // 10
    c = n % 10
    n = n // 10
    m = n % 10

    match m:
        case 1: r = "M"
        case 2: r = "MM"
        case 3: r = "MMM"

    match c:
        case 1: r = r + "C"
        case 2: r = r + "CC"
        case 3: r = r + "CCC"
        case 4: r = r + "CD"
        case 5: r = r + "D"
        case 6: r = r + "DC"
        case 7: r = r + "DCC"
        case 8: r = r + "DCCC"
        case 9: r = r + "CM"

    match d:
        case 1: r = r + "X"
        case 2: r = r + "XX"
        case 3: r = r + "XXX"
        case 4: r = r + "XL"
        case 5: r = r + "L"
        case 6: r = r + "LX"
        case 7: r = r + "LXX"
        case 8: r = r + "LXXX"
        case 9: r = r + "XC"

    match u:
        case 1: r = r + "I"
        case 2: r = r + "II"
        case 3: r = r + "III"
        case 4: r = r + "IV"
        case 5: r = r + "V"
        case 6: r = r + "VI"
        case 7: r = r + "VII"
        case 8: r = r + "VIII"
        case 9: r = r + "IX"

print()
print("Romano:", r)

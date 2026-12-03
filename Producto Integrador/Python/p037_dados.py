# Problema 37
# Tres dados: 3 seis = ORO, 2 seis = PLATA, 1 seis = BRONCE, ninguno = PERDIO

d1 = int(input("Dado 1: "))
d2 = int(input("Dado 2: "))
d3 = int(input("Dado 3: "))

if d1 == 6 and d2 == 6 and d3 == 6:
    p = "ORO"
elif (d1 == 6 and d2 == 6) or (d1 == 6 and d3 == 6) or (d2 == 6 and d3 == 6):
    p = "PLATA"
elif d1 == 6 or d2 == 6 or d3 == 6:
    p = "BRONCE"
else:
    p = "PERDIO"

print()
print("Premio:", p)

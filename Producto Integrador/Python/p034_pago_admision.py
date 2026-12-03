# Problema 34
# Importe del examen de admision segun colegio (N/P) y nivel social (A/B/C)

c = input("Colegio: ").upper()
n = input("Nivel: ").upper()
mp = 0

if c == "N":
    if n == "A":
        mp = 300
    elif n == "B":
        mp = 200
    elif n == "C":
        mp = 100
elif c == "P":
    if n == "A":
        mp = 400
    elif n == "B":
        mp = 300
    elif n == "C":
        mp = 200

print()
print("Monto a pagar:", mp)

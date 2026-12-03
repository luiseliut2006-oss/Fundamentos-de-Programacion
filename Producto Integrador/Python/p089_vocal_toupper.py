# Problema 89
# Al ingresar una letra determinar si es vocal (pasandola a mayuscula primero).

l = input("Letra: ")[0]
l = l.upper()

if l == "A":
    r = "ES VOCAL"
elif l == "E":
    r = "ES VOCAL"
elif l == "I":
    r = "ES VOCAL"
elif l == "O":
    r = "ES VOCAL"
elif l == "U":
    r = "ES VOCAL"
else:
    r = "NO ES VOCAL"

print()
print("Respuesta:", r)

# Problema 90
# Dado un caracter, ver si es letra, numero o simbolo (usando su codigo ASCII).

c = input("Caracter: ")[0]

a = ord(c.upper())

if a >= 48 and a <= 57:
    r = "ES NUMERO"
elif a >= 65 and a <= 90:
    r = "ES LETRA"
else:
    r = "ES SIMBOLO"

print()
print("Resultado:", r)

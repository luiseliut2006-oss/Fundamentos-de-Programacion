# Problema 95
# Cambiar los espacios en blanco de una frase por *

f1 = input("Frase: ")
f2 = ""

for i in range(len(f1)):
    c = f1[i]
    if c == " ":
        c = "*"
    f2 += c

print()
print("Frase encriptada:", f2)

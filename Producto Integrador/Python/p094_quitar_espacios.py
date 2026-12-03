# Problema 94
# Dada una frase devolverla sin espacios en blanco.
# Voy cortando la frase cada vez que encuentro un espacio.

f1 = input("Frase: ")
f2 = ""

p = 0
for i in range(len(f1)):
    if f1[i] == " ":
        t = f1[p:i]
        p = i + 1
        f2 = f2 + t

t = f1[p:]
f2 = f2 + t

print()
print("Frase sin espacios:", f2)

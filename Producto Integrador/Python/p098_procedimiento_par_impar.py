# Problema 98
# Par o impar usando un procedimiento.
# En python no hay paso por referencia con int/str, asi que uso una lista
# de un solo elemento para "devolver" el resultado como en el libro.


def par_impar(num, res):
    if num % 2 == 0:
        r = "PAR"
    else:
        r = "IMPAR"
    res[0] = r


n = int(input("Numero: "))
r = [""]

par_impar(n, r)

print()
print("Resultado:", r[0])

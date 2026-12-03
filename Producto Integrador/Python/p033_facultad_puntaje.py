# Problema 33
# Segun el puntaje determinar a que facultad ingreso el postulante.
# Sistemas 100, Electronica 90, Industrial 80, Administracion 70

p = int(input("Puntaje: "))

if p >= 70 and p <= 79:
    f = "ADMINISTRACION"
elif p >= 80 and p <= 89:
    f = "INDUSTRIAL"
elif p >= 90 and p <= 99:
    f = "ELECTRONICA"
elif p >= 100:
    f = "SISTEMAS"
else:
    f = "NINGUNA"

print()
print("Facultad:", f)

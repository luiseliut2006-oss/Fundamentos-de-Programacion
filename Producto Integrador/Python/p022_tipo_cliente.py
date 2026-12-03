# Problema 22
# Cliente general (G) o afiliado (A), pago al contado (C) o a plazos (P).
#   G: contado 15% desc, plazos 10% recargo
#   A: contado 20% desc, plazos 5% recargo

DESC_G = 0.15
DESC_A = 0.2
REC_G = 0.1
REC_A = 0.05

mc = float(input("Monto de compra: "))
tc = input("Tipo de cliente: ").upper()
fp = input("Forma de pago: ").upper()

if tc == "G":
    if fp == "C":
        m = mc * DESC_G
        tp = mc - m
        r = "DESCUENTO 15%"
    else:
        m = mc * REC_G
        tp = mc + m
        r = "RECARGO 10%"
else:
    if fp == "C":
        m = mc * DESC_A
        tp = mc - m
        r = "DESCUENTO 20%"
    else:
        m = mc * REC_A
        tp = mc + m
        r = "RECARGO 5%"

print()
print(r + ":", round(m, 2))
print("Total a pagar:", round(tp, 2))

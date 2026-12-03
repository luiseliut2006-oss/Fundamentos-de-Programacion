# Problema 3
# Dado el valor de venta de un producto, hallar el IGV (19%) y el precio de venta.

vv = float(input("Valor de venta: "))

igv = vv * 0.19
pv = vv + igv

print()
print("IGV:", round(igv, 2))
print("Precio de venta:", round(pv, 2))

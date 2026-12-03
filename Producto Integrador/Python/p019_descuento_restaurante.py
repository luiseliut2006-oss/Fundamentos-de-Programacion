# Problema 19
# Descuento del 10% hasta S/.100 y 20% para consumos mayores, mas IGV del 19%.

D1 = 0.1
D2 = 0.2
IGV = 0.19

c = float(input("Consumo: "))

if c <= 100:
    m_d = c * D1
else:
    m_d = c * D2

m_igv = (c - m_d) * IGV
p = c - m_d + m_igv

print()
print("Monto descuento:", round(m_d, 2))
print("Impuesto IGV:", round(m_igv, 2))
print("Importe a pagar:", round(p, 2))

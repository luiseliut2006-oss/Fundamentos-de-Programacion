# Problema 20
# Descuento por escala: hasta 100 -> 10%, mas de 100 -> 20%, mas de 200 -> 30%

D1 = 0.1
D2 = 0.2
D3 = 0.3
IGV = 0.19

c = float(input("Consumo: "))

if c > 200:
    m_d = c * D3
elif c > 100:
    m_d = c * D2
else:
    m_d = c * D1

m_igv = (c - m_d) * IGV
p = c - m_d + m_igv

print()
print("Monto descuento:", round(m_d, 2))
print("Impuesto IGV:", round(m_igv, 2))
print("Importe a pagar:", round(p, 2))

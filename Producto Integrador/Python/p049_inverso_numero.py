# Problema 49
# Devolver el inverso de un numero

n = int(input("Numero: "))
i = 0

while n > 0:
    d = n % 10
    n = n // 10
    i = i * 10 + d

print()
print("Inverso:", i)

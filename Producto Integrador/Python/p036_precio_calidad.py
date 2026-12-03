# Problema 36
# Precio segun la calidad y el producto.

c = int(input("Calidad: "))
p = int(input("Producto: "))
precio = 0

match c:
    case 1:
        match p:
            case 1: precio = 5000
            case 2: precio = 4500
            case 3: precio = 4000
    case 2:
        match p:
            case 1: precio = 4500
            case 2: precio = 4000
            case 3: precio = 3500
    case 3:
        match p:
            case 1: precio = 4000
            case 2: precio = 3500
            case 3: precio = 3000

print()
print("Precio:", precio)

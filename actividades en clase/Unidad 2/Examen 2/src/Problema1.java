import java.util.Scanner;

/*
 * Problema 1 - Implementacion de Algoritmos
 * Fundamentos de Programacion - Parcial 2
 *
 * Lee 10 productos (codigo, nombre, precio, cantidad) en una matriz de 10 x 4
 * y calcula el stock total, los productos agotados y el producto con mayor stock.
 */
public class Problema1 {

    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);

        // Dimension Productos[10,4]
        String[][] productos = new String[10][4];

        // Lectura de los productos
        for (int i = 0; i <= 9; i++) {
            System.out.println("Producto " + (i + 1));
            System.out.print("  Codigo: ");
            productos[i][0] = sc.nextLine();
            System.out.print("  Nombre: ");
            productos[i][1] = sc.nextLine();
            System.out.print("  Precio: ");
            productos[i][2] = sc.nextLine();
            System.out.print("  Cantidad: ");
            productos[i][3] = sc.nextLine();
        }

        int stockTotal = 0;
        int productosAgotados = 0;
        int mayorStock = Integer.parseInt(productos[0][3].trim());
        String codigoMayor = productos[0][0];

        // Procesamiento
        for (int i = 0; i <= 9; i++) {
            int cantidad = Integer.parseInt(productos[i][3].trim());

            stockTotal = stockTotal + cantidad;

            if (cantidad == 0) {
                productosAgotados = productosAgotados + 1;
            }

            if (cantidad > mayorStock) {
                mayorStock = cantidad;
                codigoMayor = productos[i][0];
            }
        }

        System.out.println();
        System.out.println("Stock Total = " + stockTotal);
        System.out.println("Productos Agotados = " + productosAgotados);
        System.out.println("Mayor Stock = " + mayorStock);
        System.out.println("Codigo Mayor Stock = " + codigoMayor);

        sc.close();
    }
}

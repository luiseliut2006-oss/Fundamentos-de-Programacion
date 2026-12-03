// Problema 36
// Precio segun calidad y producto (switch anidado).
import java.util.Scanner;

public class P036PrecioCalidad {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int c, p, precio = 0;

        System.out.print("Calidad: ");
        c = sc.nextInt();
        System.out.print("Producto: ");
        p = sc.nextInt();

        switch (c) {
            case 1:
                switch (p) {
                    case 1: precio = 5000; break;
                    case 2: precio = 4500; break;
                    case 3: precio = 4000; break;
                }
                break;
            case 2:
                switch (p) {
                    case 1: precio = 4500; break;
                    case 2: precio = 4000; break;
                    case 3: precio = 3500; break;
                }
                break;
            case 3:
                switch (p) {
                    case 1: precio = 4000; break;
                    case 2: precio = 3500; break;
                    case 3: precio = 3000; break;
                }
                break;
        }

        System.out.println();
        System.out.println("Precio: " + precio);
    }
}

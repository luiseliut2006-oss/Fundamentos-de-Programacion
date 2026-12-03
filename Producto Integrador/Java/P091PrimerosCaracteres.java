// Problema 91
// Los N primeros caracteres de un nombre.
import java.util.Scanner;

public class P091PrimerosCaracteres {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        String n, r;
        int c;

        System.out.print("Nombre: ");
        n = sc.next();
        System.out.print("Cantidad: ");
        c = sc.nextInt();

        r = n.substring(0, c);

        System.out.println();
        System.out.println("Respuesta: " + r);
    }
}

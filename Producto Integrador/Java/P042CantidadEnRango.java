// Problema 42
// Cantidad de enteros dentro de un rango.
import java.util.Scanner;

public class P042CantidadEnRango {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int i, ni, nf, c = 0;

        System.out.print("Num. Inicial: ");
        ni = sc.nextInt();
        System.out.print("Num. Final: ");
        nf = sc.nextInt();

        i = ni + 1;
        while (i < nf) {
            c += 1;
            i++;
        }

        System.out.println();
        System.out.println("Cantidad: " + c);
    }
}

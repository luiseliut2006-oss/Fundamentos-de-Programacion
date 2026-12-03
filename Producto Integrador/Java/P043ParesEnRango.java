// Problema 43
// Cantidad de pares dentro de un rango.
import java.util.Scanner;

public class P043ParesEnRango {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int i, ni, nf, cp = 0;

        System.out.print("Num. Inicial: ");
        ni = sc.nextInt();
        System.out.print("Num. Final: ");
        nf = sc.nextInt();

        i = ni + 1;
        while (i < nf) {
            if (i % 2 == 0) {
                cp += 1;
            }
            i++;
        }

        System.out.println();
        System.out.println("Cant. Pares: " + cp);
    }
}

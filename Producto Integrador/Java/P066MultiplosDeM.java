// Problema 66
// Cuantos multiplos de M hay en un rango.
import java.util.Scanner;

public class P066MultiplosDeM {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int ni, nf, nm, c = 0, i;

        System.out.print("Num. Inicial: ");
        ni = sc.nextInt();
        System.out.print("Num. Final: ");
        nf = sc.nextInt();
        System.out.print("Num. Multiplo: ");
        nm = sc.nextInt();

        for (i = ni; i <= nf; i++) {
            if (i % nm == 0)
                c += 1;
        }

        System.out.println();
        System.out.println("Cantidad: " + c);
    }
}

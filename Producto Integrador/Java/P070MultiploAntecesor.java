// Problema 70
// Multiplo de D anterior a N.
import java.util.Scanner;

public class P070MultiploAntecesor {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n, d, i, r = 0;

        System.out.print("Numero: ");
        n = sc.nextInt();
        System.out.print("Divisor: ");
        d = sc.nextInt();

        for (i = n - 1; i >= 1; i--) {
            if (i % d == 0) {
                r = i;
                break;
            }
        }

        System.out.println();
        System.out.println("Respuesta: " + r);
    }
}

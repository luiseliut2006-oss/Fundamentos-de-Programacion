// Problema 60
// Suma de pares e impares de los primeros N enteros.
import java.util.Scanner;

public class P060SumaParesImpares {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int i, n, sp = 0, si = 0;

        System.out.print("Numero: ");
        n = sc.nextInt();

        for (i = 1; i <= n; i += 2) {
            si += i;
        }
        for (i = 2; i <= n; i += 2) {
            sp += i;
        }

        System.out.println();
        System.out.println("Suma pares: " + sp);
        System.out.println("Suma impares: " + si);
    }
}

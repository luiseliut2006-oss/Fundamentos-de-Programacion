// Problema 44
// Cantidad de multiplos de 5 en los primeros N numeros.
import java.util.Scanner;

public class P044MultiplosDe5 {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int i, n, c = 0;

        System.out.print("Numero: ");
        n = sc.nextInt();

        i = 1;
        while (i <= n) {
            if (i % 5 == 0) {
                c += 1;
            }
            i++;
        }

        System.out.println();
        System.out.println("Cantidad: " + c);
    }
}

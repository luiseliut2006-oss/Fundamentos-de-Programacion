// Problema 67
// Factorial de un numero.
import java.util.Scanner;

public class P067Factorial {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n, i;
        long f;

        System.out.print("Numero: ");
        n = sc.nextInt();

        f = 1;
        for (i = 1; i <= n; i++)
            f *= i;

        System.out.println();
        System.out.println("Factorial: " + f);
    }
}

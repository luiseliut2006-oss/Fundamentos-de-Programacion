// Problema 61
// N^2 = 1 + 3 + 5 + ... + (2N-1)
import java.util.Scanner;

public class P061CuadradoImpares {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int i, n, c = 0;

        System.out.print("Numero: ");
        n = sc.nextInt();

        for (i = 1; i <= n; i++)
            c = c + (2 * i - 1);

        System.out.println();
        System.out.println("Cuadrado: " + c);
    }
}

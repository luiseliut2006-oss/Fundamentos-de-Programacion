// Problema 64
// Suma de la serie 1/2 + 2/3 + 3/4 + ... hasta N
import java.util.Scanner;

public class P064SumaSerie {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n;
        double s = 0;

        System.out.print("Numero: ");
        n = sc.nextInt();

        for (double i = 1; i <= n - 1; i++)
            s = s + (i / (i + 1));

        System.out.println();
        System.out.println("Suma: " + Math.round(s * 10000) / 10000.0);
    }
}

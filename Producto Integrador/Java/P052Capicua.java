// Problema 52
// Ver si un numero es capicua.
import java.util.Scanner;

public class P052Capicua {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n, i = 0, d, t;
        String r;

        System.out.print("Numero: ");
        n = sc.nextInt();

        t = n;
        while (t > 0) {
            d = t % 10;
            t = t / 10;
            i = i * 10 + d;
        }

        if (n == i)
            r = "ES CAPICUA";
        else
            r = "NO ES CAPICUA";

        System.out.println();
        System.out.println("Resultado: " + r);
    }
}

// Problema 62
// Numero perfecto (la suma de sus divisores da el numero).
import java.util.Scanner;

public class P062NumeroPerfecto {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n, s = 0, i;
        String r;

        System.out.print("Numero: ");
        n = sc.nextInt();

        for (i = 1; i <= n / 2; i++) {
            if (n % i == 0)
                s += i;
        }

        if (n == s)
            r = "PERFECTO";
        else
            r = "NO ES PERFECTO";

        System.out.println();
        System.out.println("Resultado: " + r);
    }
}

// Problema 50
// Numero cubo perfecto (armstrong), ej. 153
import java.util.Scanner;

public class P050CuboPerfecto {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int t, d, s = 0, n;
        String r;

        System.out.print("Numero: ");
        n = sc.nextInt();

        t = n;
        while (t > 0) {
            d = t % 10;
            t /= 10;
            s = s + d * d * d;
        }

        if (n == s)
            r = "CUBO PERFECTO";
        else
            r = "NO ES CUBO PERFECTO";

        System.out.println();
        System.out.println("Resultado: " + r);
    }
}

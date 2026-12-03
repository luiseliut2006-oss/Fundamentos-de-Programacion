// Problema 24
// Raices reales de ax^2 + bx + c = 0
import java.util.Locale;
import java.util.Scanner;

public class P024EcuacionSegundoGrado {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in).useLocale(Locale.US);
        double a, b, c, d, x1, x2;

        System.out.print("a: ");
        a = sc.nextDouble();
        System.out.print("b: ");
        b = sc.nextDouble();
        System.out.print("c: ");
        c = sc.nextDouble();

        d = Math.pow(b, 2) - 4 * a * c;

        if (a != 0 && d >= 0) {
            x1 = (-b + Math.sqrt(d)) / (2 * a);
            x2 = (-b - Math.sqrt(d)) / (2 * a);
        } else {
            x1 = 0;
            x2 = 0;
        }

        System.out.println();
        System.out.println("x1: " + x1);
        System.out.println("x2: " + x2);
    }
}

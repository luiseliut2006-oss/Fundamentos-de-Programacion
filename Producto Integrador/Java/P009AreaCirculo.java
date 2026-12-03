// Problema 9
// Area de un circulo A = PI * r^2
import java.util.Locale;
import java.util.Scanner;

public class P009AreaCirculo {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in).useLocale(Locale.US);
        final double PI = 3.14159;
        double a, r;

        System.out.print("Radio: ");
        r = sc.nextDouble();

        a = PI * Math.pow(r, 2);

        System.out.println();
        System.out.println("Area: " + Math.round(a * 10000) / 10000.0);
    }
}

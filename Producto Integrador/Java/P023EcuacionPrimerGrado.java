// Problema 23
// Resolver ax + b = 0
import java.util.Locale;
import java.util.Scanner;

public class P023EcuacionPrimerGrado {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in).useLocale(Locale.US);
        double a, b, x;

        System.out.print("a: ");
        a = sc.nextDouble();
        System.out.print("b: ");
        b = sc.nextDouble();

        if (a != 0) {
            x = -b / a;
        } else {
            x = 0;
        }

        System.out.println();
        System.out.println("x: " + x);
    }
}

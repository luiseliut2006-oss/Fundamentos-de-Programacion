// Problema 8
// Interes compuesto  M = (1 + r%)^t * C  ,  I = M - C
import java.util.Locale;
import java.util.Scanner;

public class P008InteresCompuesto {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in).useLocale(Locale.US);
        double c, r, t, i, m;

        System.out.print("Capital: ");
        c = sc.nextDouble();
        System.out.print("Tasa de interes: ");
        r = sc.nextDouble();
        System.out.print("Tiempo: ");
        t = sc.nextDouble();

        m = Math.pow(1 + r / 100, t) * c;
        i = m - c;

        System.out.println();
        System.out.println("Interes: " + Math.round(i * 100) / 100.0);
        System.out.println("Monto: " + Math.round(m * 100) / 100.0);
    }
}

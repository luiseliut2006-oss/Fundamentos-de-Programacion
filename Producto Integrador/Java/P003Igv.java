// Problema 3
// Dado el valor de venta, hallar el IGV (19%) y el precio de venta.
import java.util.Locale;
import java.util.Scanner;

public class P003Igv {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in).useLocale(Locale.US);
        double vv, igv, pv;

        System.out.print("Valor de venta: ");
        vv = sc.nextDouble();

        igv = vv * 0.19;
        pv = vv + igv;

        System.out.println();
        System.out.println("IGV: " + Math.round(igv * 100) / 100.0);
        System.out.println("Precio de venta: " + Math.round(pv * 100) / 100.0);
    }
}

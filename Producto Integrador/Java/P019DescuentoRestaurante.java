// Problema 19
// 10% de descuento hasta S/.100, 20% si es mayor. IGV del 19%.
import java.util.Locale;
import java.util.Scanner;

public class P019DescuentoRestaurante {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in).useLocale(Locale.US);
        final double D1 = 0.1;
        final double D2 = 0.2;
        final double IGV = 0.19;
        double c, m_d, m_igv, p;

        System.out.print("Consumo: ");
        c = sc.nextDouble();

        if (c <= 100) {
            m_d = c * D1;
        } else {
            m_d = c * D2;
        }

        m_igv = (c - m_d) * IGV;
        p = c - m_d + m_igv;

        System.out.println();
        System.out.printf(Locale.US, "Monto descuento: %.2f%n", m_d);
        System.out.printf(Locale.US, "Impuesto IGV: %.2f%n", m_igv);
        System.out.printf(Locale.US, "Importe a pagar: %.2f%n", p);
    }
}

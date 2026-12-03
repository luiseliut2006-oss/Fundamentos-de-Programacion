// Problema 20
// Descuento por escala: hasta 100 -> 10%, >100 -> 20%, >200 -> 30%
import java.util.Locale;
import java.util.Scanner;

public class P020DescuentoEscala {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in).useLocale(Locale.US);
        final double D1 = 0.1;
        final double D2 = 0.2;
        final double D3 = 0.3;
        final double IGV = 0.19;
        double c, m_d, m_igv, p;

        System.out.print("Consumo: ");
        c = sc.nextDouble();

        if (c > 200) {
            m_d = c * D3;
        } else if (c > 100) {
            m_d = c * D2;
        } else {
            m_d = c * D1;
        }

        m_igv = (c - m_d) * IGV;
        p = c - m_d + m_igv;

        System.out.println();
        System.out.printf(Locale.US, "Monto descuento: %.2f%n", m_d);
        System.out.printf(Locale.US, "Impuesto IGV: %.2f%n", m_igv);
        System.out.printf(Locale.US, "Importe a pagar: %.2f%n", p);
    }
}

// Problema 22
// Cliente G o A, pago al contado (C) o a plazos (P).
import java.util.Locale;
import java.util.Scanner;

public class P022TipoCliente {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in).useLocale(Locale.US);
        final double DESC_G = 0.15;
        final double DESC_A = 0.2;
        final double REC_G = 0.1;
        final double REC_A = 0.05;
        double mc, m, tp;
        char tc, fp;
        String r;

        System.out.print("Monto de compra: ");
        mc = sc.nextDouble();
        System.out.print("Tipo de cliente: ");
        tc = Character.toUpperCase(sc.next().charAt(0));
        System.out.print("Forma de pago: ");
        fp = Character.toUpperCase(sc.next().charAt(0));

        if (tc == 'G') {
            if (fp == 'C') {
                m = mc * DESC_G;
                tp = mc - m;
                r = "DESCUENTO 15%";
            } else {
                m = mc * REC_G;
                tp = mc + m;
                r = "RECARGO 10%";
            }
        } else {
            if (fp == 'C') {
                m = mc * DESC_A;
                tp = mc - m;
                r = "DESCUENTO 20%";
            } else {
                m = mc * REC_A;
                tp = mc + m;
                r = "RECARGO 5%";
            }
        }

        System.out.println();
        System.out.println(r + ": " + m);
        System.out.println("Total a pagar: " + tp);
    }
}

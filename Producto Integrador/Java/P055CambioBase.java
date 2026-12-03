// Problema 55
// Convertir un numero base 10 a otra base menor que 10.
import java.util.Scanner;

public class P055CambioBase {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n, b, d, r = 0, p = 1;

        System.out.print("Numero Base 10: ");
        n = sc.nextInt();
        System.out.print("Convertir a base: ");
        b = sc.nextInt();

        // cada residuo va en su lugar: unidades, decenas, centenas...
        while (n > 0) {
            d = n % b;
            n /= b;
            r = r + d * p;
            p = p * 10;
        }

        System.out.println();
        System.out.println("Resultado: " + r);
    }
}

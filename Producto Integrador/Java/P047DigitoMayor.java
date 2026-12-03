// Problema 47
// Digito mayor de un numero.
import java.util.Scanner;

public class P047DigitoMayor {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int d, m = 0, n;

        System.out.print("Numero: ");
        n = sc.nextInt();

        while (n > 0) {
            d = n % 10;
            if (d > m) {
                m = d;
            }
            n /= 10;
        }

        System.out.println();
        System.out.println("Digito mayor: " + m);
    }
}

// Problema 46
// Cantidad de digitos pares de un numero.
import java.util.Scanner;

public class P046DigitosPares {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int d, c = 0, n;

        System.out.print("Numero: ");
        n = sc.nextInt();

        while (n > 0) {
            d = n % 10;
            if (d % 2 == 0) {
                c += 1;
            }
            n /= 10;
        }

        System.out.println();
        System.out.println("Cant. Digitos pares: " + c);
    }
}

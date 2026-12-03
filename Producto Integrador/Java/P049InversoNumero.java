// Problema 49
// Inverso de un numero.
import java.util.Scanner;

public class P049InversoNumero {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int d, n, i = 0;

        System.out.print("Numero: ");
        n = sc.nextInt();

        while (n > 0) {
            d = n % 10;
            n = n / 10;
            i = i * 10 + d;
        }

        System.out.println();
        System.out.println("Inverso: " + i);
    }
}

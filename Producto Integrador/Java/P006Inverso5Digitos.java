// Problema 6
// Dado un numero de 5 digitos devolverlo en orden inverso.
import java.util.Scanner;

public class P006Inverso5Digitos {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n, ni, r;

        System.out.print("Numero: ");
        n = sc.nextInt();

        r = n % 10;
        n = n / 10;
        ni = r * 10;

        r = n % 10;
        n = n / 10;
        ni = (ni + r) * 10;

        r = n % 10;
        n = n / 10;
        ni = (ni + r) * 10;

        r = n % 10;
        n = n / 10;
        ni = (ni + r) * 10;

        ni = ni + n;

        System.out.println();
        System.out.println("Inverso: " + ni);
    }
}

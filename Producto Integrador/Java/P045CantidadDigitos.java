// Problema 45
// Cuantos digitos tiene un numero.
import java.util.Scanner;

public class P045CantidadDigitos {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n, c = 0;

        System.out.print("Numero: ");
        n = sc.nextInt();

        while (n > 0) {
            n = n / 10;
            c += 1;
        }

        System.out.println();
        System.out.println("Cant. Digitos: " + c);
    }
}

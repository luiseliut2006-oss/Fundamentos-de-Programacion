// Problema 17
// Si el numero no es par devolver el doble, si es par el triple.
import java.util.Scanner;

public class P017DobleTriple {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n, r;

        System.out.print("Numero: ");
        n = sc.nextInt();

        if (!(n % 2 == 0)) {
            r = n * 2;
        } else {
            r = n * 3;
        }

        System.out.println();
        System.out.println("Resultado: " + r);
    }
}

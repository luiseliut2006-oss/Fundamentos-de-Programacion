// Problema 2
// Hallar el cociente y el residuo de dos numeros enteros.
import java.util.Scanner;

public class P002CocienteResiduo {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n1, n2, c, r;

        System.out.print("Numero 1: ");
        n1 = sc.nextInt();
        System.out.print("Numero 2: ");
        n2 = sc.nextInt();

        c = n1 / n2;
        r = n1 % n2;

        System.out.println();
        System.out.println("Cociente: " + c);
        System.out.println("Residuo: " + r);
    }
}

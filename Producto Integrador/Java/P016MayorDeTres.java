// Problema 16
// Dados tres numeros enteros devolver el mayor.
import java.util.Scanner;

public class P016MayorDeTres {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n1, n2, n3, m;

        System.out.print("Numero 1: ");
        n1 = sc.nextInt();
        System.out.print("Numero 2: ");
        n2 = sc.nextInt();
        System.out.print("Numero 3: ");
        n3 = sc.nextInt();

        if (n1 > n2) {
            if (n1 > n3) {
                m = n1;
            } else {
                m = n3;
            }
        } else {
            if (n2 > n3) {
                m = n2;
            } else {
                m = n3;
            }
        }

        System.out.println();
        System.out.println("Mayor: " + m);
    }
}

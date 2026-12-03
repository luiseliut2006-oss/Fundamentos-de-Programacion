// Problema 5
// Hallar la raiz n-esima de a.
import java.util.Scanner;

public class P005Radicacion {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int a, n, r;

        System.out.print("a: ");
        a = sc.nextInt();
        System.out.print("n: ");
        n = sc.nextInt();

        // le sumo un poquito por si pow da 2.9999999
        r = (int) (Math.pow(a, 1.0 / n) + 0.0000001);

        System.out.println();
        System.out.println("Radicacion: " + r);
    }
}

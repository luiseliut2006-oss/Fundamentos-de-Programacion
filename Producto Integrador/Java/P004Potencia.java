// Problema 4
// Hallar la potencia a^n (a y n enteros positivos).
import java.util.Scanner;

public class P004Potencia {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int a, n, p;

        System.out.print("a: ");
        a = sc.nextInt();
        System.out.print("n: ");
        n = sc.nextInt();

        p = (int) Math.pow(a, n);

        System.out.println();
        System.out.println("Potencia: " + p);
    }
}

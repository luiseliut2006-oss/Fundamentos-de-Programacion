// Problema 51
// Cociente y residuo con restas sucesivas.
import java.util.Scanner;

public class P051DivisionRestas {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n, d, c = 0, r;

        System.out.print("Numerador: ");
        n = sc.nextInt();
        System.out.print("Denominador: ");
        d = sc.nextInt();

        while (n >= d) {
            n -= d;
            c++;
        }
        r = n;

        System.out.println();
        System.out.println("Cociente: " + c);
        System.out.println("Residuo: " + r);
    }
}

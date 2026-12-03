// Problema 1
// Dados dos numeros enteros, hallar la suma.
import java.util.Scanner;

public class P001Suma {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n1, n2, s;

        System.out.print("Numero 1: ");
        n1 = sc.nextInt();
        System.out.print("Numero 2: ");
        n2 = sc.nextInt();

        s = n1 + n2;

        System.out.println();
        System.out.println("Suma: " + s);
    }
}

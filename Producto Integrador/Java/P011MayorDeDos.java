// Problema 11
// Dados dos numeros enteros diferentes devolver el mayor.
import java.util.Scanner;

public class P011MayorDeDos {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n1, n2, m = 0;

        System.out.print("Numero 1: ");
        n1 = sc.nextInt();
        System.out.print("Numero 2: ");
        n2 = sc.nextInt();

        if (n1 > n2)
            m = n1;
        if (n2 > n1)
            m = n2;

        System.out.println();
        System.out.println("Mayor: " + m);
    }
}

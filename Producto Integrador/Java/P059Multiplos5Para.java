// Problema 59
// Cantidad de multiplos de 5 (for de 5 en 5)
import java.util.Scanner;

public class P059Multiplos5Para {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int i, n, c = 0;

        System.out.print("Numero: ");
        n = sc.nextInt();

        for (i = 5; i <= n; i += 5)
            c += 1;

        System.out.println();
        System.out.println("Cantidad: " + c);
    }
}

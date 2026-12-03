// Problema 72
// Dados 5 numeros, obtener el mayor.
import java.util.Scanner;

public class P072MayorVector {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int m = 0, i;
        int[] n = new int[5];

        for (i = 0; i < 5; i++) {
            System.out.print("Numero " + (i + 1) + ": ");
            n[i] = sc.nextInt();
        }

        for (i = 0; i <= 4; i++) {
            if (n[i] > m)
                m = n[i];
        }

        System.out.println();
        System.out.println("Mayor: " + m);
    }
}

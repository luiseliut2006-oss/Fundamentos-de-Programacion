// Problema 77
// Ordenar 4 numeros con burbuja.
import java.util.Scanner;

public class P077Burbuja {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int tmp, i, j, LI, LS;
        int[] n = new int[4];

        for (i = 0; i < 4; i++) {
            System.out.print("Numero " + (i + 1) + ": ");
            n[i] = sc.nextInt();
        }

        LI = 0;
        LS = n.length - 1;
        for (i = LI; i <= LS - 1; i++) {
            for (j = LI; j <= LS - 1; j++) {
                if (n[j] > n[j + 1]) {
                    tmp = n[j];
                    n[j] = n[j + 1];
                    n[j + 1] = tmp;
                }
            }
        }

        System.out.println();
        System.out.println("Ordenado");
        for (i = 0; i < 4; i++)
            System.out.println("Numero " + (i + 1) + ": " + n[i]);
    }
}

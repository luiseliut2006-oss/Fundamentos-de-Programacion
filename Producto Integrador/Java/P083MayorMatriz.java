// Problema 83
// Numero mayor de una matriz de 3x2.
import java.util.Scanner;

public class P083MayorMatriz {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int m, i, j;
        int[][] n = new int[3][2];

        for (i = 0; i < 3; i++) {
            for (j = 0; j < 2; j++) {
                System.out.print("Numero (" + i + "," + j + "): ");
                n[i][j] = sc.nextInt();
            }
        }

        m = n[0][0];
        for (i = 0; i <= 2; i++) {
            for (j = 0; j <= 1; j++) {
                if (n[i][j] > m)
                    m = n[i][j];
            }
        }

        System.out.println();
        System.out.println("Mayor: " + m);
    }
}

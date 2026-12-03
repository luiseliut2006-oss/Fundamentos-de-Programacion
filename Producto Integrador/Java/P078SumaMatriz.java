// Problema 78
// Suma de los numeros de una matriz de 3x2.
import java.util.Scanner;

public class P078SumaMatriz {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int s = 0, i, j;
        int[][] n = new int[3][2];

        for (i = 0; i < 3; i++) {
            for (j = 0; j < 2; j++) {
                System.out.print("Numero (" + i + "," + j + "): ");
                n[i][j] = sc.nextInt();
            }
        }

        for (i = 0; i <= 2; i++)
            for (j = 0; j <= 1; j++)
                s += n[i][j];

        System.out.println();
        System.out.println("Suma: " + s);
    }
}

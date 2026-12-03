// Problema 80
// Matriz de 3x2, cantidad de pares e impares.
import java.util.Scanner;

public class P080ParesImparesMatriz {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int cp = 0, ci = 0, i, j;
        int[][] n = new int[3][2];

        for (i = 0; i < 3; i++) {
            for (j = 0; j < 2; j++) {
                System.out.print("Numero (" + i + "," + j + "): ");
                n[i][j] = sc.nextInt();
            }
        }

        for (i = 0; i <= 2; i++) {
            for (j = 0; j <= 1; j++) {
                if (n[i][j] % 2 == 0)
                    cp += 1;
                else
                    ci += 1;
            }
        }

        System.out.println();
        System.out.println("Cant. Pares: " + cp);
        System.out.println("Cant. Impares: " + ci);
    }
}

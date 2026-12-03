// Problema 85
// Ordenar los 9 numeros de una matriz de 3x3.
import java.util.Scanner;

public class P085OrdenarMatriz {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int tmp, i, j, x, LS;
        int[][] n = new int[3][3];
        int[] o = new int[9];

        for (i = 0; i < 3; i++) {
            for (j = 0; j < 3; j++) {
                System.out.print("Numero (" + i + "," + j + "): ");
                n[i][j] = sc.nextInt();
            }
        }

        // matriz -> vector
        x = 0;
        for (i = 0; i <= 2; i++) {
            for (j = 0; j <= 2; j++) {
                o[x] = n[i][j];
                x++;
            }
        }

        // burbuja
        LS = o.length - 1;
        for (i = 0; i <= LS - 1; i++) {
            for (j = 0; j <= LS - 1; j++) {
                if (o[j] > o[j + 1]) {
                    tmp = o[j + 1];
                    o[j + 1] = o[j];
                    o[j] = tmp;
                }
            }
        }

        // vector -> matriz
        x = 0;
        for (i = 0; i <= 2; i++) {
            for (j = 0; j <= 2; j++) {
                n[i][j] = o[x];
                x++;
            }
        }

        System.out.println();
        System.out.println("Ordenado");
        for (i = 0; i < 3; i++)
            for (j = 0; j < 3; j++)
                System.out.println("Numero (" + i + "," + j + "): " + n[i][j]);
    }
}

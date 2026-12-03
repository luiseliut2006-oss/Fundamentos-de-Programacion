// Problema 84
// Ordenar cada columna de una matriz de 3x2.
import java.util.Scanner;

public class P084OrdenarColumnas {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int tmp, i, j, LS;
        int[][] n = new int[3][2];

        for (i = 0; i < 3; i++) {
            for (j = 0; j < 2; j++) {
                System.out.print("Numero (" + i + "," + j + "): ");
                n[i][j] = sc.nextInt();
            }
        }

        LS = 2;
        for (i = 0; i <= LS - 1; i++) {
            for (j = 0; j <= LS - 1; j++) {
                if (n[j][0] > n[j + 1][0]) {
                    tmp = n[j][0];
                    n[j][0] = n[j + 1][0];
                    n[j + 1][0] = tmp;
                }
                if (n[j][1] > n[j + 1][1]) {
                    tmp = n[j][1];
                    n[j][1] = n[j + 1][1];
                    n[j + 1][1] = tmp;
                }
            }
        }

        System.out.println();
        System.out.println("Ordenado por columnas");
        for (i = 0; i < 3; i++)
            for (j = 0; j < 2; j++)
                System.out.println("Numero (" + i + "," + j + "): " + n[i][j]);
    }
}

// Problema 82
// Suma de dos matrices de 2x2.
import java.util.Scanner;

public class P082SumaMatrices {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int i, j;
        int[][] a = new int[2][2];
        int[][] b = new int[2][2];
        int[][] c = new int[2][2];

        System.out.println("Arreglo A:");
        System.out.println("===========");
        for (i = 0; i < 2; i++) {
            for (j = 0; j < 2; j++) {
                System.out.print("Numero (" + i + "," + j + "): ");
                a[i][j] = sc.nextInt();
            }
        }

        System.out.println();
        System.out.println("Arreglo B:");
        System.out.println("===========");
        for (i = 0; i < 2; i++) {
            for (j = 0; j < 2; j++) {
                System.out.print("Numero (" + i + "," + j + "): ");
                b[i][j] = sc.nextInt();
            }
        }

        for (i = 0; i <= 1; i++) {
            for (j = 0; j <= 1; j++)
                c[i][j] = a[i][j] + b[i][j];
        }

        System.out.println();
        System.out.println("Arreglo C:");
        System.out.println("===========");
        for (i = 0; i < 2; i++)
            for (j = 0; j < 2; j++)
                System.out.println("Numero (" + i + "," + j + "): " + c[i][j]);
    }
}

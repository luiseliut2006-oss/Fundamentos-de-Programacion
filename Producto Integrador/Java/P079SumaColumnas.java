// Problema 79
// Matriz de 4x3, suma de cada columna.
import java.util.Scanner;

public class P079SumaColumnas {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int s0 = 0, s1 = 0, s2 = 0, i, j;
        int[][] n = new int[4][3];

        for (i = 0; i < 4; i++) {
            for (j = 0; j < 3; j++) {
                System.out.print("Numero (" + i + "," + j + "): ");
                n[i][j] = sc.nextInt();
            }
        }

        for (i = 0; i <= 3; i++) {
            s0 += n[i][0];
            s1 += n[i][1];
            s2 += n[i][2];
        }

        System.out.println();
        System.out.println("Suma Col. 0: " + s0);
        System.out.println("Suma Col. 1: " + s1);
        System.out.println("Suma Col. 2: " + s2);
    }
}

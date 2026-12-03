// Problema 81
// Buscar un numero en una matriz de 4x3.
import java.util.Scanner;

public class P081BuscarEnMatriz {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int nb, i, j, p1, p2;
        String r;
        int[][] n = new int[4][3];

        for (i = 0; i < 4; i++) {
            for (j = 0; j < 3; j++) {
                System.out.print("Numero (" + i + "," + j + "): ");
                n[i][j] = sc.nextInt();
            }
        }
        System.out.print("Numero a buscar: ");
        nb = sc.nextInt();

        r = "NO EXISTE";
        p1 = -1;
        p2 = -1;
        for (i = 0; i <= 3; i++) {
            for (j = 0; j <= 2; j++) {
                if (n[i][j] == nb) {
                    r = "SI EXISTE";
                    p1 = i;
                    p2 = j;
                    break;
                }
            }
            if (r.equals("SI EXISTE"))
                break;
        }

        System.out.println();
        System.out.println("Respuesta: " + r);
        System.out.println("Posicion 1era Dim.: " + p1);
        System.out.println("Posicion 2da Dim.: " + p2);
    }
}

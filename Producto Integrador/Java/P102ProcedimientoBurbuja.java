// Problema 102
// Burbuja con un procedimiento (el arreglo se pasa por referencia).
import java.util.Scanner;

public class P102ProcedimientoBurbuja {

    static void ordenar(int[] n) {
        int tmp, i, j, LI, LS;
        LI = 0;
        LS = 3;
        for (i = LI; i <= LS - 1; i++) {
            for (j = LI; j <= LS - 1; j++) {
                if (n[j] > n[j + 1]) {
                    tmp = n[j];
                    n[j] = n[j + 1];
                    n[j + 1] = tmp;
                }
            }
        }
    }

    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int[] n = new int[4];

        for (int i = 0; i < 4; i++) {
            System.out.print("Numero " + (i + 1) + ": ");
            n[i] = sc.nextInt();
        }

        ordenar(n);

        System.out.println();
        System.out.println("Ordenado");
        for (int i = 0; i < 4; i++)
            System.out.println("Numero " + (i + 1) + ": " + n[i]);
    }
}

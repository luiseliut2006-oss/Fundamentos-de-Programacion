// Problema 76
// Cuantos numeros del arreglo A estan en el arreglo B.
import java.util.Scanner;

public class P076ComunesAenB {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int c = 0, i, j;
        int[] a = new int[4];
        int[] b = new int[4];

        System.out.println("Arreglo A");
        System.out.println("==========");
        for (i = 0; i < 4; i++) {
            System.out.print("Numero " + (i + 1) + ": ");
            a[i] = sc.nextInt();
        }

        System.out.println();
        System.out.println("Arreglo B");
        System.out.println("==========");
        for (i = 0; i < 4; i++) {
            System.out.print("Numero " + (i + 1) + ": ");
            b[i] = sc.nextInt();
        }

        for (i = 0; i <= 3; i++) {
            for (j = 0; j <= 3; j++) {
                if (a[i] == b[j])
                    c += 1;
            }
        }

        System.out.println();
        System.out.println("Cantidad: " + c);
    }
}

// Problema 74
// Cantidad de primos en 5 numeros.
import java.util.Scanner;

public class P074PrimosVector {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int c = 0, i, j;
        boolean flag;
        int[] n = new int[5];

        for (i = 0; i < 5; i++) {
            System.out.print("Numero " + (i + 1) + ": ");
            n[i] = sc.nextInt();
        }

        for (i = 0; i <= 4; i++) {
            flag = true;
            for (j = 2; j <= n[i] / 2; j++) {
                if (n[i] % j == 0) {
                    flag = false;
                    break;
                }
            }
            if (flag)
                c += 1;
        }

        System.out.println();
        System.out.println("Cantidad: " + c);
    }
}

// Problema 73
// 5 numeros y un divisor, cuantos son multiplos.
import java.util.Scanner;

public class P073MultiplosVector {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int d, i, c = 0;
        int[] n = new int[5];

        for (i = 0; i < 5; i++) {
            System.out.print("Numero " + (i + 1) + ": ");
            n[i] = sc.nextInt();
        }
        System.out.print("Divisor: ");
        d = sc.nextInt();

        for (i = 0; i <= 4; i++) {
            if (n[i] % d == 0)
                c += 1;
        }

        System.out.println();
        System.out.println("Cantidad: " + c);
    }
}

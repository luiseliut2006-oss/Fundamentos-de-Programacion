// Problema 41
// Suma de los primeros N numeros naturales (while)
import java.util.Scanner;

public class P041SumaNMientras {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int i, n, s = 0;

        System.out.print("Numero: ");
        n = sc.nextInt();

        i = 1;
        while (i <= n) {
            s = s + i;
            i = i + 1;
        }

        System.out.println();
        System.out.println("Suma: " + s);
    }
}

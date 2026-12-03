// Problema 56
// Suma de los primeros N numeros naturales (for)
import java.util.Scanner;

public class P056SumaNPara {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int i, n, s = 0;

        System.out.print("Numero: ");
        n = sc.nextInt();

        for (i = 1; i <= n; i++)
            s = s + i;

        System.out.println();
        System.out.println("Suma: " + s);
    }
}

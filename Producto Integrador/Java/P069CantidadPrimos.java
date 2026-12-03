// Problema 69
// Cuantos primos hay en los primeros N numeros.
import java.util.Scanner;

public class P069CantidadPrimos {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n, c = 0, i, j;
        boolean flag;

        System.out.print("Numero: ");
        n = sc.nextInt();

        for (i = 2; i <= n; i++) {
            flag = true;
            for (j = 2; j <= i / 2; j++) {
                if (i % j == 0) {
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

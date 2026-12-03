// Problema 68
// Ver si un numero es primo (for)
import java.util.Scanner;

public class P068PrimoPara {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n, i;
        boolean flag;
        String r;

        System.out.print("Numero: ");
        n = sc.nextInt();

        flag = true;
        for (i = 2; i <= n / 2; i++) {
            if (n % i == 0) {
                flag = false;
                break;
            }
        }

        if (flag)
            r = "ES PRIMO";
        else
            r = "NO ES PRIMO";

        System.out.println();
        System.out.println("Respuesta: " + r);
    }
}

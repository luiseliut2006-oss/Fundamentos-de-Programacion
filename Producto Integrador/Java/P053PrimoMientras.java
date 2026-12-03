// Problema 53
// Ver si un numero es primo (while)
import java.util.Scanner;

public class P053PrimoMientras {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n, i;
        boolean flag;
        String r;

        System.out.print("Numero: ");
        n = sc.nextInt();

        flag = true;
        i = 2;
        while (i <= n / 2) {
            if (n % i == 0) {
                flag = false;
                break;
            }
            i++;
        }

        if (flag)
            r = "ES PRIMO";
        else
            r = "NO ES PRIMO";

        System.out.println();
        System.out.println("Respuesta: " + r);
    }
}

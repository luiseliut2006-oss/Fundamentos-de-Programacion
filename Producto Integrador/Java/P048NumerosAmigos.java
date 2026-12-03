// Problema 48
// Ver si dos numeros son amigos (while)
import java.util.Scanner;

public class P048NumerosAmigos {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int i, n1, n2, s1 = 0, s2 = 0;
        String r;

        System.out.print("Numero 1: ");
        n1 = sc.nextInt();
        System.out.print("Numero 2: ");
        n2 = sc.nextInt();

        i = 1;
        while (i <= n1 / 2) {
            if (n1 % i == 0) {
                s1 += i;
            }
            i++;
        }

        i = 1;
        while (i <= n2 / 2) {
            if (n2 % i == 0) {
                s2 += i;
            }
            i++;
        }

        if (n1 == s2 && n2 == s1)
            r = "SON AMIGOS";
        else
            r = "NO SON AMIGOS";

        System.out.println();
        System.out.println("Resultado: " + r);
    }
}

// Problema 54
// Ver si un numero pertenece a una base.
import java.util.Scanner;

public class P054NumeroBase {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n, b, d;
        boolean flag;
        String r;

        System.out.print("Numero: ");
        n = sc.nextInt();
        System.out.print("Base: ");
        b = sc.nextInt();

        flag = true;
        while (n > 0) {
            d = n % 10;
            n /= 10;
            if (d >= b) {
                flag = false;
                break;
            }
        }

        if (flag)
            r = "BASE CORRECTA";
        else
            r = "BASE INCORRECTA";

        System.out.println();
        System.out.println("Resultado: " + r);
    }
}

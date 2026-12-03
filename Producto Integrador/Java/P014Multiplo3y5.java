// Problema 14
// Determinar si un numero es multiplo de 3 y 5.
import java.util.Scanner;

public class P014Multiplo3y5 {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n;
        String r;

        System.out.print("Numero: ");
        n = sc.nextInt();

        if (n % 3 == 0 && n % 5 == 0) {
            r = "SI ES MULTIPLO DE 3 Y 5";
        } else {
            r = "NO ES MULTIPLO DE 3 Y 5";
        }

        System.out.println();
        System.out.println("Resultado: " + r);
    }
}

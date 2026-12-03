// Problema 15
// Determinar si un numero entero es par o impar.
import java.util.Scanner;

public class P015ParImpar {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n;
        String r;

        System.out.print("Numero: ");
        n = sc.nextInt();

        if (n % 2 == 0) {
            r = "PAR";
        } else {
            r = "IMPAR";
        }

        System.out.println();
        System.out.println("Resultado: " + r);
    }
}

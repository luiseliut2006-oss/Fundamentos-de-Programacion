// Problema 12
// Determinar si un numero es positivo, negativo o neutro.
import java.util.Scanner;

public class P012PositivoNegativo {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n;
        String r = "";

        System.out.print("Numero: ");
        n = sc.nextInt();

        if (n > 0) {
            r = "POSITIVO";
        }
        if (n < 0) {
            r = "NEGATIVO";
        }
        if (n == 0) {
            r = "NEUTRO";
        }

        System.out.println();
        System.out.println("Resultado: " + r);
    }
}

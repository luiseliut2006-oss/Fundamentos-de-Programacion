// Problema 71
// Dados 5 numeros en un arreglo, obtener la suma.
import java.util.Scanner;

public class P071SumaVector {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int s = 0, i;
        int[] n = new int[5];

        for (i = 0; i < 5; i++) {
            System.out.print("Numero " + (i + 1) + ": ");
            n[i] = sc.nextInt();
        }

        for (i = 0; i <= 4; i++)
            s += n[i];

        System.out.println();
        System.out.println("Suma: " + s);
    }
}

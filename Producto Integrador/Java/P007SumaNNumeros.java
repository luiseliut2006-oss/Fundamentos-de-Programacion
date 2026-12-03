// Problema 7
// Suma de los N primeros enteros positivos: n(n+1)/2
import java.util.Scanner;

public class P007SumaNNumeros {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n, s;

        System.out.print("Numero: ");
        n = sc.nextInt();

        s = (n * (n + 1)) / 2;

        System.out.println();
        System.out.println("Suma: " + s);
    }
}

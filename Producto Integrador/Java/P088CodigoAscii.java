// Problema 88
// Codigo ASCII de un caracter.
import java.util.Scanner;

public class P088CodigoAscii {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        char c;
        int a;

        System.out.print("Caracter: ");
        c = sc.next().charAt(0);

        a = (int) c;

        System.out.println();
        System.out.println("ASCII: " + a);
    }
}

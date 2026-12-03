// Problema 13
// Dado un caracter determinar si es vocal.
import java.util.Scanner;

public class P013EsVocal {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        char c;
        String r;

        System.out.print("Caracter: ");
        c = sc.next().charAt(0);

        r = "NO ES VOCAL";
        if (c == 'a' || c == 'A') {
            r = "ES VOCAL";
        }
        if (c == 'e' || c == 'E') {
            r = "ES VOCAL";
        }
        if (c == 'i' || c == 'I') {
            r = "ES VOCAL";
        }
        if (c == 'o' || c == 'O') {
            r = "ES VOCAL";
        }
        if (c == 'u' || c == 'U') {
            r = "ES VOCAL";
        }

        System.out.println();
        System.out.println("Resultado: " + r);
    }
}

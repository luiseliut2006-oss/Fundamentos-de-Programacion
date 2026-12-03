// Problema 93
// Cuantas veces se repite una letra en una frase.
import java.util.Scanner;

public class P093RepeticionesLetra {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        String f, l;
        int c = 0, i;

        System.out.print("Frase: ");
        f = sc.nextLine();
        System.out.print("Letra: ");
        l = sc.next();

        for (i = 0; i <= f.length() - 1; i++) {
            if (Character.toUpperCase(f.charAt(i)) == Character.toUpperCase(l.charAt(0)))
                c++;
        }

        System.out.println();
        System.out.println("Cantidad: " + c);
    }
}

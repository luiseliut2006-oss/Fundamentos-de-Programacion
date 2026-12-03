// Problema 94
// Frase sin espacios en blanco.
import java.util.Scanner;

public class P094QuitarEspacios {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        String f1, f2 = "", t;
        int i, p;

        System.out.print("Frase: ");
        f1 = sc.nextLine();

        p = 0;
        for (i = 0; i < f1.length(); i++) {
            if (f1.substring(i, i + 1).equals(" ")) {
                t = f1.substring(p, i);
                p = i + 1;
                f2 = f2 + t;
            }
        }
        t = f1.substring(p, i);
        f2 = f2 + t;

        System.out.println();
        System.out.println("Frase sin espacios: " + f2);
    }
}

// Problema 95
// Cambiar los espacios de una frase por *
import java.util.Scanner;

public class P095EspaciosAsterisco {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        String f1, f2 = "", c;
        int i;

        System.out.print("Frase: ");
        f1 = sc.nextLine();

        for (i = 0; i <= f1.length() - 1; i++) {
            c = f1.substring(i, i + 1);
            if (c.equals(" ")) {
                c = "*";
            }
            f2 += c;
        }

        System.out.println();
        System.out.println("Frase encriptada: " + f2);
    }
}

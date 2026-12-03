// Problema 29
// Determinar si una letra es vocal (si / sino si)
import java.util.Scanner;

public class P029VocalSiSino {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        char l;
        String r;

        System.out.print("Letra: ");
        l = sc.next().charAt(0);

        if (l == 'a' || l == 'A')
            r = "ES VOCAL";
        else if (l == 'e' || l == 'E')
            r = "ES VOCAL";
        else if (l == 'i' || l == 'I')
            r = "ES VOCAL";
        else if (l == 'o' || l == 'O')
            r = "ES VOCAL";
        else if (l == 'u' || l == 'U')
            r = "ES VOCAL";
        else
            r = "NO ES VOCAL";

        System.out.println();
        System.out.println("Resultado: " + r);
    }
}

// Problema 65
// Cantidad de positivos y negativos en un rango.
import java.util.Scanner;

public class P065PositivosNegativos {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int ni, nf, cp = 0, cn = 0, i;

        System.out.print("Num. Inicial: ");
        ni = sc.nextInt();
        System.out.print("Num. Final: ");
        nf = sc.nextInt();

        for (i = ni; i <= nf; i++) {
            if (i != 0) {
                if (i < 0)
                    cn += 1;
                else
                    cp += 1;
            }
        }

        System.out.println();
        System.out.println("Cant. Positivo: " + cp);
        System.out.println("Cant. Negativo: " + cn);
    }
}

// Problema 25
// Hora del siguiente segundo.
import java.util.Scanner;

public class P025SiguienteSegundo {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int h, m, s;

        System.out.print("Hora: ");
        h = sc.nextInt();
        System.out.print("Minuto: ");
        m = sc.nextInt();
        System.out.print("Segundo: ");
        s = sc.nextInt();

        s += 1;
        if (s == 60) {
            s = 0;
            m += 1;
            if (m == 60) {
                m = 0;
                h += 1;
                if (h == 24) {
                    h = 0;
                }
            }
        }

        System.out.println();
        System.out.println("Hora: " + h);
        System.out.println("Minuto: " + m);
        System.out.println("Segundo: " + s);
    }
}

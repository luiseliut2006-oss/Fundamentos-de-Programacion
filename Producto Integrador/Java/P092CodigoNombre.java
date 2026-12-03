// Problema 92
// Codigo = primera letra + tercera letra + ultima letra + longitud
import java.util.Scanner;

public class P092CodigoNombre {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        String p, t, u, n, c;
        String l;

        System.out.print("Nombre: ");
        n = sc.next();

        p = n.substring(0, 1);
        t = n.substring(2, 3);
        u = n.substring(n.length() - 1);
        l = String.valueOf(n.length());

        c = p + t + u + l;

        System.out.println();
        System.out.println("Codigo: " + c);
    }
}

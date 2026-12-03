// Problema 37
// Calificar el lanzamiento de 3 dados segun la cantidad de seis.
import java.util.Scanner;

public class P037Dados {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int d1, d2, d3;
        String p;

        System.out.print("Dado 1: ");
        d1 = sc.nextInt();
        System.out.print("Dado 2: ");
        d2 = sc.nextInt();
        System.out.print("Dado 3: ");
        d3 = sc.nextInt();

        if (d1 == 6 && d2 == 6 && d3 == 6)
            p = "ORO";
        else if ((d1 == 6 && d2 == 6) || (d1 == 6 && d3 == 6) || (d2 == 6 && d3 == 6))
            p = "PLATA";
        else if (d1 == 6 || d2 == 6 || d3 == 6)
            p = "BRONCE";
        else
            p = "PERDIO";

        System.out.println();
        System.out.println("Premio: " + p);
    }
}

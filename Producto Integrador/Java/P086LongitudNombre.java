// Problema 86
// Cantidad de caracteres de un nombre.
import java.util.Scanner;

public class P086LongitudNombre {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        String nom;
        int can;

        System.out.print("Nombre: ");
        nom = sc.next();

        can = nom.length();

        System.out.println();
        System.out.println("Cantidad: " + can);
    }
}

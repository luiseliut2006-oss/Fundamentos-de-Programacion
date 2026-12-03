// Problema 87
// Nombre y apellido en mayusculas separados por coma.
import java.util.Scanner;

public class P087NombreMayusculas {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        String nom, ape, nomape;

        System.out.print("Nombre: ");
        nom = sc.next();
        System.out.print("Apellido: ");
        ape = sc.next();

        nomape = nom.toUpperCase() + ", " + ape.toUpperCase();

        System.out.println();
        System.out.println("Nombre y Apellido: " + nomape);
    }
}

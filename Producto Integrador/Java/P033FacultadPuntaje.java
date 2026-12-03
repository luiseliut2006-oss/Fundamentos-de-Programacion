// Problema 33
// Facultad segun el puntaje de ingreso.
import java.util.Scanner;

public class P033FacultadPuntaje {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int p;
        String f;

        System.out.print("Puntaje: ");
        p = sc.nextInt();

        if (p >= 70 && p <= 79)
            f = "ADMINISTRACION";
        else if (p >= 80 && p <= 89)
            f = "INDUSTRIAL";
        else if (p >= 90 && p <= 99)
            f = "ELECTRONICA";
        else if (p >= 100)
            f = "SISTEMAS";
        else
            f = "NINGUNA";

        System.out.println();
        System.out.println("Facultad: " + f);
    }
}

// Problema 26
// Numero del 1 al 4 -> estacion del año
import java.util.Scanner;

public class P026EstacionNumero {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n;
        String e = "";

        System.out.print("Numero: ");
        n = sc.nextInt();

        switch (n) {
            case 1:
                e = "VERANO";
                break;
            case 2:
                e = "OTOÑO";
                break;
            case 3:
                e = "INVIERNO";
                break;
            case 4:
                e = "PRIMAVERA";
                break;
        }

        System.out.println();
        System.out.println("Estacion: " + e);
    }
}

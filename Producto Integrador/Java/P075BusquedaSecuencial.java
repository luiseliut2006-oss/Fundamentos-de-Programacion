// Problema 75
// Busqueda secuencial en 7 numeros.
import java.util.Scanner;

public class P075BusquedaSecuencial {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int nb, p, i;
        String r;
        int[] n = new int[7];

        for (i = 0; i < 7; i++) {
            System.out.print("Numero " + (i + 1) + ": ");
            n[i] = sc.nextInt();
        }
        System.out.print("Numero a buscar: ");
        nb = sc.nextInt();

        r = "NO EXISTE";
        p = -1;
        for (i = 0; i <= 6; i++) {
            if (n[i] == nb) {
                r = "EXISTE";
                p = i;
                break;
            }
        }

        System.out.println();
        System.out.println("Respuesta: " + r);
        System.out.println("Posicion: " + p);
    }
}

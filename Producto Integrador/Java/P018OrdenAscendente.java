// Problema 18
// Dados 3 numeros devolverlos en orden ascendente.
import java.util.Scanner;

public class P018OrdenAscendente {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n1, n2, n3, mayor, inter, menor;

        System.out.print("Numero 1: ");
        n1 = sc.nextInt();
        System.out.print("Numero 2: ");
        n2 = sc.nextInt();
        System.out.print("Numero 3: ");
        n3 = sc.nextInt();

        if (n1 > n2 && n1 > n3) {
            mayor = n1;
        } else if (n2 > n1 && n2 > n3) {
            mayor = n2;
        } else {
            mayor = n3;
        }

        if (n1 < n2 && n1 < n3) {
            menor = n1;
        } else if (n2 < n1 && n2 < n3) {
            menor = n2;
        } else {
            menor = n3;
        }

        inter = (n1 + n2 + n3) - (mayor + menor);

        System.out.println();
        System.out.println("Mayor: " + mayor);
        System.out.println("Intermedio: " + inter);
        System.out.println("Menor: " + menor);
    }
}

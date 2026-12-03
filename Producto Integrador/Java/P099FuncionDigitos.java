// Problema 99
// Cantidad de digitos con una funcion.
import java.util.Scanner;

public class P099FuncionDigitos {

    static int cantidadDigitos(int num) {
        int c = 0;
        while (num > 0) {
            num = num / 10;
            c += 1;
        }
        return c;
    }

    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n, c;

        System.out.print("Numero: ");
        n = sc.nextInt();

        c = cantidadDigitos(n);

        System.out.println();
        System.out.println("Cant. Digitos: " + c);
    }
}

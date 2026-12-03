// Problema 98
// Par o impar con un procedimiento.
// Java no tiene paso por referencia para String, entonces uso un arreglo
// de un elemento para que el procedimiento pueda "regresar" el resultado.
import java.util.Scanner;

public class P098ProcedimientoParImpar {

    static void parImpar(int num, String[] res) {
        String r;
        if (num % 2 == 0) {
            r = "PAR";
        } else {
            r = "IMPAR";
        }
        res[0] = r;
    }

    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n;
        String[] r = new String[1];

        System.out.print("Numero: ");
        n = sc.nextInt();

        parImpar(n, r);

        System.out.println();
        System.out.println("Resultado: " + r[0]);
    }
}

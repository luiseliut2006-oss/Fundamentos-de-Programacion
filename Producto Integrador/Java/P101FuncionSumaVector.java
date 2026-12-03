// Problema 101
// Suma de 5 numeros de un arreglo con una funcion.
import java.util.Scanner;

public class P101FuncionSumaVector {

    static int sumar(int[] num) {
        int s = 0;
        for (int i = 0; i <= 4; i++)
            s += num[i];
        return s;
    }

    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int s;
        int[] n = new int[5];

        for (int i = 0; i < 5; i++) {
            System.out.print("Numero " + (i + 1) + ": ");
            n[i] = sc.nextInt();
        }

        s = sumar(n);

        System.out.println();
        System.out.println("Suma: " + s);
    }
}

// Problema 96
// Suma de dos numeros con una funcion.
import java.util.Scanner;

public class P096FuncionSumar {

    static int sumar(int num1, int num2) {
        int s;
        s = num1 + num2;
        return s;
    }

    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n1, n2, s;

        System.out.print("Numero 1: ");
        n1 = sc.nextInt();
        System.out.print("Numero 2: ");
        n2 = sc.nextInt();

        s = sumar(n1, n2);

        System.out.println();
        System.out.println("Suma: " + s);
    }
}

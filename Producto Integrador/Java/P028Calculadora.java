// Problema 28
// Operacion entre dos numeros segun el operador (+ - * /)
import java.util.Scanner;

public class P028Calculadora {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n1, n2, r = 0;
        char op;

        System.out.print("Operacion: ");
        op = sc.next().charAt(0);
        System.out.print("Numero 1: ");
        n1 = sc.nextInt();
        System.out.print("Numero 2: ");
        n2 = sc.nextInt();

        if (op == '+') {
            r = n1 + n2;
        } else if (op == '-') {
            r = n1 - n2;
        } else if (op == '*') {
            r = n1 * n2;
        } else if (op == '/') {
            if (n2 != 0)
                r = n1 / n2;
            else
                r = 0;
        }

        System.out.println();
        System.out.println("Resultado: " + r);
    }
}

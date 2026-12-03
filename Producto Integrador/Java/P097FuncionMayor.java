// Problema 97
// Mayor de dos numeros con una funcion.
import java.util.Scanner;

public class P097FuncionMayor {

    static int mayor(int n1, int n2) {
        int m = 0;
        if (n1 > n2)
            m = n1;
        if (n2 > n1)
            m = n2;
        return m;
    }

    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n1, n2, m;

        System.out.print("Numero 1: ");
        n1 = sc.nextInt();
        System.out.print("Numero 2: ");
        n2 = sc.nextInt();

        m = mayor(n1, n2);

        System.out.println();
        System.out.println("Mayor: " + m);
    }
}

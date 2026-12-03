// Problema 100
// Factorial con una funcion.
import java.util.Scanner;

public class P100FuncionFactorial {

    static long factorial(int num) {
        long f = 1;
        for (int i = 1; i <= num; i++)
            f *= i;
        return f;
    }

    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        int n;
        long f;

        System.out.print("Numero: ");
        n = sc.nextInt();

        f = factorial(n);

        System.out.println();
        System.out.println("Factorial: " + f);
    }
}

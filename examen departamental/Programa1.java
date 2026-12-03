import java.util.Scanner;

public class Programa1 {

    public static void main(String[] args) {
        Scanner leer = new Scanner(System.in);
        final int N = 6;
        int[][] matriz = new int[N][N];

        System.out.println("Llenado de la matriz de " + N + "x" + N);
        for (int fila = 0; fila < N; fila++) {
            for (int col = 0; col < N; col++) {
                System.out.print("Posicion [" + fila + "," + col + "]: ");
                matriz[fila][col] = leer.nextInt();
            }
        }

        int sumaPrincipal = 0, sumaSecundaria = 0;
        int mayor = matriz[0][0];
        int filaMayor = 0, columnaMayor = 0;

        for (int fila = 0; fila < N; fila++) {
            int sumaFila = 0;

            for (int col = 0; col < N; col++) {
                int valor = matriz[fila][col];
                sumaFila += valor;

                if (valor > mayor) {
                    mayor = valor;
                    filaMayor = fila;
                    columnaMayor = col;
                }
                if (fila == col) {
                    sumaPrincipal += valor;
                }
                if (fila + col == N - 1) {
                    sumaSecundaria += valor;
                }
            }

            System.out.println("Suma fila " + (fila + 1) + " = " + sumaFila);
        }

        for (int col = 0; col < N; col++) {
            int sumaColumna = 0;
            for (int fila = 0; fila < N; fila++) {
                sumaColumna += matriz[fila][col];
            }
            System.out.println("Suma columna " + (col + 1) + " = " + sumaColumna);
        }

        System.out.println("Diagonal principal = " + sumaPrincipal);
        System.out.println("Diagonal secundaria = " + sumaSecundaria);
        System.out.println("Mayor = " + mayor);
        System.out.println("Posicion = (" + filaMayor + "," + columnaMayor + ")");

        leer.close();
    }
}

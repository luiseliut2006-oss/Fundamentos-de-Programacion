// Problema 10
// Convertir segundos a horas, minutos y segundos.
import java.util.Scanner;

public class P010ConvertirSegundos {
    public static void main(String[] args) {
        Scanner sc = new Scanner(System.in);
        final int HORA = 3600;
        final int MINUTO = 60;
        int t, h, m, s;

        System.out.print("Tiempo en segundos: ");
        t = sc.nextInt();

        h = t / HORA;
        t = t % HORA;
        m = t / MINUTO;
        s = t % MINUTO;

        System.out.println();
        System.out.println("Hora: " + h);
        System.out.println("Minuto: " + m);
        System.out.println("Segundo: " + s);
    }
}

import java.util.Scanner;

/*
 * Problema 2 - Construccion del Menu Principal del Sistema POS
 * Fundamentos de Programacion - Parcial 2
 *
 * Muestra el menu de la tienda usando un arreglo de opciones, un ciclo para
 * la numeracion y procedimientos/funciones para mostrar y leer datos.
 */
public class Problema2 {

    static Scanner sc = new Scanner(System.in);

    public static void main(String[] args) {
        String[] opciones = {"Productos", "Punto de Venta", "Inventario", "Ventas", "Salida"};
        int opcion;

        do {
            MostrarMenu(opciones);
            opcion = LeerOpcion(1, opciones.length);
            EjecutarOpcion(opcion);
        } while (opcion != opciones.length);

        sc.close();
    }

    // Procedimiento: muestra el encabezado y las opciones numeradas con un ciclo
    public static void MostrarMenu(String opciones[]) {
        System.out.println();
        System.out.println("====================================");
        System.out.println("TIENDA DE ABARROTES LA PEQUEÑA");
        System.out.println("====================================");
        System.out.println();
        for (int i = 0; i < opciones.length; i++) {
            System.out.println((i + 1) + ". " + opciones[i]);
        }
        System.out.println();
    }

    // Funcion: lee una linea de texto del usuario
    public static String LeerTexto(String mensaje) {
        System.out.print(mensaje);
        return sc.nextLine().trim();
    }

    // Funcion: lee y valida la opcion (vacia, no numerica o fuera de rango)
    public static int LeerOpcion(int min, int max) {
        while (true) {
            String entrada = LeerTexto("Seleccione una opcion: ");

            if (entrada.isEmpty()) {
                System.out.println("Error: la opcion no puede estar vacia.");
                continue;
            }

            int valor;
            try {
                valor = Integer.parseInt(entrada);
            } catch (NumberFormatException e) {
                System.out.println("Error: debe escribir un numero.");
                continue;
            }

            if (valor < min || valor > max) {
                System.out.println("Error: opcion fuera de rango (" + min + " - " + max + ").");
                continue;
            }

            return valor;
        }
    }

    // Procedimiento: muestra el mensaje de la opcion seleccionada
    public static void EjecutarOpcion(int opcion) {
        switch (opcion) {
            case 1:
                System.out.println("Menu Productos");
                break;
            case 2:
                System.out.println("Menu Punto de Venta");
                break;
            case 3:
                System.out.println("Menu Inventario");
                break;
            case 4:
                System.out.println("Menu Ventas");
                break;
            case 5:
                System.out.println("Salida del Sistema");
                break;
        }
    }
}

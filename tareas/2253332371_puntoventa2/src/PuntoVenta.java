import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.text.SimpleDateFormat;
import java.util.Date;

public class PuntoVenta {

    private static final BufferedReader ENTRADA = new BufferedReader(new InputStreamReader(System.in));
    private static String idTicket = "000";

    public static void main(String[] args) {
        MenuPrincipal();
    }

    public static String MostrarMenu(String[] opciones) {
        String menu = "";
        for (String opcion : opciones) {
            menu += opcion + "\n";
        }
        return menu;
    }

    public static String Dialogo(String texto) {
        System.out.print(texto);
        try {
            String respuesta = ENTRADA.readLine();
            return respuesta == null ? "" : respuesta.trim();
        } catch (IOException error) {
            return "";
        }
    }

    public static String DesplegarMenu(String titulo, String[] menu) {
        String texto = "\n====================================\n";
        texto += titulo + "\n";
        texto += "====================================\n";
        texto += MostrarMenu(menu);
        texto += "Que opcion deseas: ";
        return Dialogo(texto);
    }

    public static String Fecha() {
        SimpleDateFormat formato = new SimpleDateFormat("dd-MM-yyyy");
        return formato.format(new Date());
    }

    public static String IdTicketSiguiente(String idticket) {
        int siguiente = Integer.parseInt(idticket) + 1;
        return String.format("%03d", siguiente);
    }

    public static void MenuPrincipal() {
        String opcion;
        String[] menu = { "1. Productos", "2. Punto de Venta", "3. Inventario", "4. Ventas", "5. Salida" };

        do {
            opcion = DesplegarMenu("MENU PRINCIPAL", menu);
            if (opcion.equals("")) {
                System.out.println("opcion incorrecta");
            } else {
                switch (opcion) {
                    case "1" -> MenuProductos();
                    case "2" -> {
                        idTicket = IdTicketSiguiente(idTicket);
                        MenuPuntoVenta(idTicket);
                    }
                    case "3" -> MenuInventario();
                    case "4" -> System.out.println("Seleccionaste Ventas");
                    case "5" -> System.out.println("Salida del sistema");
                    default -> System.out.println("No existe esta opcion");
                }
            }
        } while (!opcion.equals("5"));
    }

    public static void MenuProductos() {
        String opcion;
        String[] menu = { "1. Modificar", "2. Listado", "3. Salida" };

        do {
            opcion = DesplegarMenu("MENU PRODUCTOS", menu);
            if (opcion.equals("")) {
                System.out.println("opcion incorrecta");
            } else {
                switch (opcion) {
                    case "1" -> System.out.println("Seleccionaste Modificar producto");
                    case "2" -> System.out.println("Seleccionaste Listado de productos");
                    case "3" -> System.out.println("Salida de Productos");
                    default -> System.out.println("No existe esta opcion");
                }
            }
        } while (!opcion.equals("3"));
    }

    public static void MenuInventario() {
        String opcion;
        String[] menu = { "1. Listado", "2. Agregar", "3. Salida" };

        do {
            opcion = DesplegarMenu("MENU INVENTARIO", menu);
            if (opcion.equals("")) {
                System.out.println("opcion incorrecta");
            } else {
                switch (opcion) {
                    case "1" -> System.out.println("Seleccionaste Listado de inventario");
                    case "2" -> System.out.println("Seleccionaste Agregar al inventario");
                    case "3" -> System.out.println("Salida de Inventario");
                    default -> System.out.println("No existe esta opcion");
                }
            }
        } while (!opcion.equals("3"));
    }

    public static void MenuPuntoVenta(String idticket) {
        String opcion;
        boolean pago = false;
        String[] menu = { "1. Agregar", "2. Eliminar", "3. Listado", "4. Pagar", "5. Salida" };

        do {
            String titulo = "PUNTO DE VENTA\nFecha: " + Fecha() + "\nTicket: " + idticket;
            opcion = DesplegarMenu(titulo, menu);
            if (opcion.equals("")) {
                System.out.println("opcion incorrecta");
            } else {
                switch (opcion) {
                    case "1" -> System.out.println("Seleccionaste Agregar producto al ticket");
                    case "2" -> System.out.println("Seleccionaste Eliminar producto del ticket");
                    case "3" -> System.out.println("Seleccionaste Listado del ticket");
                    case "4" -> {
                        pago = true;
                        System.out.println("Seleccionaste Pagar ticket y salir");
                        opcion = "5";
                    }
                    case "5" -> {
                        if (!pago) {
                            System.out.println("No pago el ticket");
                        }
                        System.out.println("Salida de Punto de Venta");
                    }
                    default -> System.out.println("No existe esta opcion");
                }
            }
        } while (!opcion.equals("5"));
    }
}

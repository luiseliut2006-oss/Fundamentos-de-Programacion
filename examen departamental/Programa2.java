public class Programa2 {

    public static void main(String[] args) {
        char[][] figura = new char[10][10];

        for (int f = 0; f < 10; f++) {
            int abrir;
            if (f <= 3) {
                abrir = f;
            } else {
                abrir = f - 2;
            }

            for (int c = 0; c < 10; c++) {
                boolean esCopa = f <= 6 && c >= 4 - abrir && c <= 5 + abrir;
                boolean esTronco = (f == 7 || f == 8) && (c == 4 || c == 5);

                if (esCopa || esTronco) {
                    figura[f][c] = '*';
                } else {
                    figura[f][c] = ' ';
                }
            }
        }

        for (int f = 0; f < 10; f++) {
            for (int c = 0; c < 10; c++) {
                System.out.print(figura[f][c]);
            }
            System.out.println();
        }
    }
}

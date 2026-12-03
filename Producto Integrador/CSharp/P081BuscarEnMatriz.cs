// Problema 81
// Buscar un numero en una matriz de 4x3.
using System;

class P081BuscarEnMatriz
{
    static void Main()
    {
        int nb, i, j, p1, p2;
        string r;
        int[,] n = new int[4, 3];

        for (i = 0; i < 4; i++)
        {
            for (j = 0; j < 3; j++)
            {
                Console.Write("Numero (" + i + "," + j + "): ");
                n[i, j] = int.Parse(Console.ReadLine());
            }
        }
        Console.Write("Numero a buscar: ");
        nb = int.Parse(Console.ReadLine());

        r = "NO EXISTE";
        p1 = -1;
        p2 = -1;
        for (i = 0; i <= 3; i++)
        {
            for (j = 0; j <= 2; j++)
            {
                if (n[i, j] == nb)
                {
                    r = "SI EXISTE";
                    p1 = i;
                    p2 = j;
                    break;
                }
            }
            if (r == "SI EXISTE")
                break;
        }

        Console.WriteLine();
        Console.WriteLine("Respuesta: " + r);
        Console.WriteLine("Posicion 1era Dim.: " + p1);
        Console.WriteLine("Posicion 2da Dim.: " + p2);
    }
}

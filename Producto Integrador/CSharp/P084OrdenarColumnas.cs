// Problema 84
// Ordenar cada columna de una matriz de 3x2.
using System;

class P084OrdenarColumnas
{
    static void Main()
    {
        int tmp, i, j, LS;
        int[,] n = new int[3, 2];

        for (i = 0; i < 3; i++)
        {
            for (j = 0; j < 2; j++)
            {
                Console.Write("Numero (" + i + "," + j + "): ");
                n[i, j] = int.Parse(Console.ReadLine());
            }
        }

        LS = 2;
        for (i = 0; i <= LS - 1; i++)
        {
            for (j = 0; j <= LS - 1; j++)
            {
                if (n[j, 0] > n[j + 1, 0])
                {
                    tmp = n[j, 0];
                    n[j, 0] = n[j + 1, 0];
                    n[j + 1, 0] = tmp;
                }
                if (n[j, 1] > n[j + 1, 1])
                {
                    tmp = n[j, 1];
                    n[j, 1] = n[j + 1, 1];
                    n[j + 1, 1] = tmp;
                }
            }
        }

        Console.WriteLine();
        Console.WriteLine("Ordenado por columnas");
        for (i = 0; i < 3; i++)
            for (j = 0; j < 2; j++)
                Console.WriteLine("Numero (" + i + "," + j + "): " + n[i, j]);
    }
}

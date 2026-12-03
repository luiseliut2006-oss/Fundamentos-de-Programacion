// Problema 85
// Ordenar una matriz de 3x3 (pasandola a un vector).
using System;

class P085OrdenarMatriz
{
    static void Main()
    {
        int tmp, i, j, x, LS;
        int[,] n = new int[3, 3];
        int[] o = new int[9];

        for (i = 0; i < 3; i++)
        {
            for (j = 0; j < 3; j++)
            {
                Console.Write("Numero (" + i + "," + j + "): ");
                n[i, j] = int.Parse(Console.ReadLine());
            }
        }

        x = 0;
        for (i = 0; i <= 2; i++)
        {
            for (j = 0; j <= 2; j++)
            {
                o[x] = n[i, j];
                x++;
            }
        }

        LS = o.Length - 1;
        for (i = 0; i <= LS - 1; i++)
        {
            for (j = 0; j <= LS - 1; j++)
            {
                if (o[j] > o[j + 1])
                {
                    tmp = o[j + 1];
                    o[j + 1] = o[j];
                    o[j] = tmp;
                }
            }
        }

        x = 0;
        for (i = 0; i <= 2; i++)
        {
            for (j = 0; j <= 2; j++)
            {
                n[i, j] = o[x];
                x++;
            }
        }

        Console.WriteLine();
        Console.WriteLine("Ordenado");
        for (i = 0; i < 3; i++)
            for (j = 0; j < 3; j++)
                Console.WriteLine("Numero (" + i + "," + j + "): " + n[i, j]);
    }
}

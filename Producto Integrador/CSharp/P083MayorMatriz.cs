// Problema 83
// Mayor de una matriz de 3x2.
using System;

class P083MayorMatriz
{
    static void Main()
    {
        int m, i, j;
        int[,] n = new int[3, 2];

        for (i = 0; i < 3; i++)
        {
            for (j = 0; j < 2; j++)
            {
                Console.Write("Numero (" + i + "," + j + "): ");
                n[i, j] = int.Parse(Console.ReadLine());
            }
        }

        m = n[0, 0];
        for (i = 0; i <= 2; i++)
        {
            for (j = 0; j <= 1; j++)
            {
                if (n[i, j] > m)
                    m = n[i, j];
            }
        }

        Console.WriteLine();
        Console.WriteLine("Mayor: " + m);
    }
}

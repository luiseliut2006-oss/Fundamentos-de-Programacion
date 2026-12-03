// Problema 78
// Suma de una matriz de 3x2.
using System;

class P078SumaMatriz
{
    static void Main()
    {
        int s = 0, i, j;
        int[,] n = new int[3, 2];

        for (i = 0; i < 3; i++)
        {
            for (j = 0; j < 2; j++)
            {
                Console.Write("Numero (" + i + "," + j + "): ");
                n[i, j] = int.Parse(Console.ReadLine());
            }
        }

        for (i = 0; i <= 2; i++)
            for (j = 0; j <= 1; j++)
                s += n[i, j];

        Console.WriteLine();
        Console.WriteLine("Suma: " + s);
    }
}

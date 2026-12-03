// Problema 79
// Suma de cada columna de una matriz de 4x3.
using System;

class P079SumaColumnas
{
    static void Main()
    {
        int s0 = 0, s1 = 0, s2 = 0, i, j;
        int[,] n = new int[4, 3];

        for (i = 0; i < 4; i++)
        {
            for (j = 0; j < 3; j++)
            {
                Console.Write("Numero (" + i + "," + j + "): ");
                n[i, j] = int.Parse(Console.ReadLine());
            }
        }

        for (i = 0; i <= 3; i++)
        {
            s0 += n[i, 0];
            s1 += n[i, 1];
            s2 += n[i, 2];
        }

        Console.WriteLine();
        Console.WriteLine("Suma Col. 0: " + s0);
        Console.WriteLine("Suma Col. 1: " + s1);
        Console.WriteLine("Suma Col. 2: " + s2);
    }
}

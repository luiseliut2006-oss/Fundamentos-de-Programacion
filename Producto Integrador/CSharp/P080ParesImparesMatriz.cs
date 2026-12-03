// Problema 80
// Pares e impares en una matriz de 3x2.
using System;

class P080ParesImparesMatriz
{
    static void Main()
    {
        int cp = 0, ci = 0, i, j;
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
        {
            for (j = 0; j <= 1; j++)
            {
                if (n[i, j] % 2 == 0)
                    cp += 1;
                else
                    ci += 1;
            }
        }

        Console.WriteLine();
        Console.WriteLine("Cant. Pares: " + cp);
        Console.WriteLine("Cant. Impares: " + ci);
    }
}

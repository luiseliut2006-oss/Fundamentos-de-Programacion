// Problema 82
// Suma de dos matrices de 2x2.
using System;

class P082SumaMatrices
{
    static void Main()
    {
        int i, j;
        int[,] a = new int[2, 2];
        int[,] b = new int[2, 2];
        int[,] c = new int[2, 2];

        Console.WriteLine("Arreglo A:");
        Console.WriteLine("===========");
        for (i = 0; i < 2; i++)
        {
            for (j = 0; j < 2; j++)
            {
                Console.Write("Numero (" + i + "," + j + "): ");
                a[i, j] = int.Parse(Console.ReadLine());
            }
        }

        Console.WriteLine();
        Console.WriteLine("Arreglo B:");
        Console.WriteLine("===========");
        for (i = 0; i < 2; i++)
        {
            for (j = 0; j < 2; j++)
            {
                Console.Write("Numero (" + i + "," + j + "): ");
                b[i, j] = int.Parse(Console.ReadLine());
            }
        }

        for (i = 0; i <= 1; i++)
            for (j = 0; j <= 1; j++)
                c[i, j] = a[i, j] + b[i, j];

        Console.WriteLine();
        Console.WriteLine("Arreglo C:");
        Console.WriteLine("===========");
        for (i = 0; i < 2; i++)
            for (j = 0; j < 2; j++)
                Console.WriteLine("Numero (" + i + "," + j + "): " + c[i, j]);
    }
}

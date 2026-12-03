// Problema 77
// Ordenar 4 numeros con burbuja.
using System;

class P077Burbuja
{
    static void Main()
    {
        int tmp, i, j, LI, LS;
        int[] n = new int[4];

        for (i = 0; i < 4; i++)
        {
            Console.Write("Numero " + (i + 1) + ": ");
            n[i] = int.Parse(Console.ReadLine());
        }

        LI = 0;
        LS = n.Length - 1;
        for (i = LI; i <= LS - 1; i++)
        {
            for (j = LI; j <= LS - 1; j++)
            {
                if (n[j] > n[j + 1])
                {
                    tmp = n[j];
                    n[j] = n[j + 1];
                    n[j + 1] = tmp;
                }
            }
        }

        Console.WriteLine();
        Console.WriteLine("Ordenado");
        for (i = 0; i < 4; i++)
            Console.WriteLine("Numero " + (i + 1) + ": " + n[i]);
    }
}

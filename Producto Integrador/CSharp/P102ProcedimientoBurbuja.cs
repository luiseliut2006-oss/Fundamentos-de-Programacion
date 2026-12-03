// Problema 102
// Burbuja con un procedimiento.
using System;

class P102ProcedimientoBurbuja
{
    static void Ordenar(int[] n)
    {
        int tmp, i, j, LI, LS;
        LI = 0;
        LS = 3;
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
    }

    static void Main()
    {
        int[] n = new int[4];

        for (int i = 0; i < 4; i++)
        {
            Console.Write("Numero " + (i + 1) + ": ");
            n[i] = int.Parse(Console.ReadLine());
        }

        Ordenar(n);

        Console.WriteLine();
        Console.WriteLine("Ordenado");
        for (int i = 0; i < 4; i++)
            Console.WriteLine("Numero " + (i + 1) + ": " + n[i]);
    }
}

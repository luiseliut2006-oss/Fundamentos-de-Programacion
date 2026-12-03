// Problema 76
// Cuantos numeros de A estan en B.
using System;

class P076ComunesAenB
{
    static void Main()
    {
        int c = 0, i, j;
        int[] a = new int[4];
        int[] b = new int[4];

        Console.WriteLine("Arreglo A");
        Console.WriteLine("==========");
        for (i = 0; i < 4; i++)
        {
            Console.Write("Numero " + (i + 1) + ": ");
            a[i] = int.Parse(Console.ReadLine());
        }

        Console.WriteLine();
        Console.WriteLine("Arreglo B");
        Console.WriteLine("==========");
        for (i = 0; i < 4; i++)
        {
            Console.Write("Numero " + (i + 1) + ": ");
            b[i] = int.Parse(Console.ReadLine());
        }

        for (i = 0; i <= 3; i++)
        {
            for (j = 0; j <= 3; j++)
            {
                if (a[i] == b[j])
                    c += 1;
            }
        }

        Console.WriteLine();
        Console.WriteLine("Cantidad: " + c);
    }
}

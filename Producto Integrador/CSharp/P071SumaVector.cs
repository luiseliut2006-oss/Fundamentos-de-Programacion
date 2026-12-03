// Problema 71
// Suma de 5 numeros en un arreglo.
using System;

class P071SumaVector
{
    static void Main()
    {
        int s = 0, i;
        int[] n = new int[5];

        for (i = 0; i < 5; i++)
        {
            Console.Write("Numero " + (i + 1) + ": ");
            n[i] = int.Parse(Console.ReadLine());
        }

        for (i = 0; i <= 4; i++)
            s += n[i];

        Console.WriteLine();
        Console.WriteLine("Suma: " + s);
    }
}

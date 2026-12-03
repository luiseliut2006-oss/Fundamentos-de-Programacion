// Problema 41
// Suma de los primeros N numeros (while)
using System;

class P041SumaNMientras
{
    static void Main()
    {
        int i, n, s = 0;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        i = 1;
        while (i <= n)
        {
            s = s + i;
            i = i + 1;
        }

        Console.WriteLine();
        Console.WriteLine("Suma: " + s);
    }
}

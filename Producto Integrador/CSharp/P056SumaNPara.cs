// Problema 56
// Suma de los primeros N numeros (for)
using System;

class P056SumaNPara
{
    static void Main()
    {
        int i, n, s = 0;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        for (i = 1; i <= n; i++)
            s = s + i;

        Console.WriteLine();
        Console.WriteLine("Suma: " + s);
    }
}

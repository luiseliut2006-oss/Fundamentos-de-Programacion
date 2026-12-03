// Problema 60
// Suma de pares e impares.
using System;

class P060SumaParesImpares
{
    static void Main()
    {
        int i, n, sp = 0, si = 0;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        for (i = 1; i <= n; i += 2)
            si += i;
        for (i = 2; i <= n; i += 2)
            sp += i;

        Console.WriteLine();
        Console.WriteLine("Suma pares: " + sp);
        Console.WriteLine("Suma impares: " + si);
    }
}

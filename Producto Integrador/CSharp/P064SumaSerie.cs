// Problema 64
// Serie 1/2 + 2/3 + 3/4 + ...
using System;

class P064SumaSerie
{
    static void Main()
    {
        int n;
        double s = 0;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        for (double i = 1; i <= n - 1; i++)
            s = s + (i / (i + 1));

        Console.WriteLine();
        Console.WriteLine("Suma: " + Math.Round(s, 4));
    }
}

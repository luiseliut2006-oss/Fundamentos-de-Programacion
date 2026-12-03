// Problema 7
// Suma de los N primeros enteros: n(n+1)/2
using System;

class P007SumaNNumeros
{
    static void Main()
    {
        int n, s;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        s = (n * (n + 1)) / 2;

        Console.WriteLine();
        Console.WriteLine("Suma: " + s);
    }
}

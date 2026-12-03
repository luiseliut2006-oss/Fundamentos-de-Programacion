// Problema 4
// Potencia a^n (enteros positivos)
using System;

class P004Potencia
{
    static void Main()
    {
        int a, n, p;

        Console.Write("a: ");
        a = int.Parse(Console.ReadLine());
        Console.Write("n: ");
        n = int.Parse(Console.ReadLine());

        p = (int)Math.Pow(a, n);

        Console.WriteLine();
        Console.WriteLine("Potencia: " + p);
    }
}

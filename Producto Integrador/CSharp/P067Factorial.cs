// Problema 67
// Factorial.
using System;

class P067Factorial
{
    static void Main()
    {
        int n, i;
        long f;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        f = 1;
        for (i = 1; i <= n; i++)
            f *= i;

        Console.WriteLine();
        Console.WriteLine("Factorial: " + f);
    }
}

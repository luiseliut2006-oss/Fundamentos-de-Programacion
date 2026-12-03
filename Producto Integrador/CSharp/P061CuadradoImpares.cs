// Problema 61
// Cuadrado sumando impares.
using System;

class P061CuadradoImpares
{
    static void Main()
    {
        int i, n, c = 0;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        for (i = 1; i <= n; i++)
            c = c + (2 * i - 1);

        Console.WriteLine();
        Console.WriteLine("Cuadrado: " + c);
    }
}

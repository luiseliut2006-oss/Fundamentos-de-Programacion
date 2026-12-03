// Problema 55
// Base 10 a otra base menor que 10.
using System;

class P055CambioBase
{
    static void Main()
    {
        int n, b, d, r = 0, p = 1;

        Console.Write("Numero Base 10: ");
        n = int.Parse(Console.ReadLine());
        Console.Write("Convertir a base: ");
        b = int.Parse(Console.ReadLine());

        // cada residuo va en su posicion (unidades, decenas, ...)
        while (n > 0)
        {
            d = n % b;
            n /= b;
            r = r + d * p;
            p = p * 10;
        }

        Console.WriteLine();
        Console.WriteLine("Resultado: " + r);
    }
}

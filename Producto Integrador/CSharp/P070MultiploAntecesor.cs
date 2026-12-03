// Problema 70
// Multiplo antecesor.
using System;

class P070MultiploAntecesor
{
    static void Main()
    {
        int n, d, i, r = 0;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());
        Console.Write("Divisor: ");
        d = int.Parse(Console.ReadLine());

        for (i = n - 1; i >= 1; i--)
        {
            if (i % d == 0)
            {
                r = i;
                break;
            }
        }

        Console.WriteLine();
        Console.WriteLine("Respuesta: " + r);
    }
}

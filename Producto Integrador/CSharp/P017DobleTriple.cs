// Problema 17
// Doble si no es par, triple si es par.
using System;

class P017DobleTriple
{
    static void Main()
    {
        int n, r;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        if (!(n % 2 == 0))
            r = n * 2;
        else
            r = n * 3;

        Console.WriteLine();
        Console.WriteLine("Resultado: " + r);
    }
}

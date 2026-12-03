// Problema 44
// Multiplos de 5 en los primeros N numeros.
using System;

class P044MultiplosDe5
{
    static void Main()
    {
        int i, n, c = 0;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        i = 1;
        while (i <= n)
        {
            if (i % 5 == 0)
                c += 1;
            i++;
        }

        Console.WriteLine();
        Console.WriteLine("Cantidad: " + c);
    }
}

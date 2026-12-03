// Problema 66
// Multiplos de M en un rango.
using System;

class P066MultiplosDeM
{
    static void Main()
    {
        int ni, nf, nm, c = 0, i;

        Console.Write("Num. Inicial: ");
        ni = int.Parse(Console.ReadLine());
        Console.Write("Num. Final: ");
        nf = int.Parse(Console.ReadLine());
        Console.Write("Num. Multiplo: ");
        nm = int.Parse(Console.ReadLine());

        for (i = ni; i <= nf; i++)
        {
            if (i % nm == 0)
                c += 1;
        }

        Console.WriteLine();
        Console.WriteLine("Cantidad: " + c);
    }
}

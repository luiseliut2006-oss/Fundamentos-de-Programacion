// Problema 42
// Cantidad de enteros en un rango.
using System;

class P042CantidadEnRango
{
    static void Main()
    {
        int i, ni, nf, c = 0;

        Console.Write("Num. Inicial: ");
        ni = int.Parse(Console.ReadLine());
        Console.Write("Num. Final: ");
        nf = int.Parse(Console.ReadLine());

        i = ni + 1;
        while (i < nf)
        {
            c += 1;
            i++;
        }

        Console.WriteLine();
        Console.WriteLine("Cantidad: " + c);
    }
}

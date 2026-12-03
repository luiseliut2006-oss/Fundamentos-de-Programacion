// Problema 57
// Cantidad de enteros en un rango (for)
using System;

class P057CantidadRangoPara
{
    static void Main()
    {
        int i, ni, nf, c = 0;

        Console.Write("Num. Inicial: ");
        ni = int.Parse(Console.ReadLine());
        Console.Write("Num. Final: ");
        nf = int.Parse(Console.ReadLine());

        ni = ni + 1;
        nf = nf - 1;
        for (i = ni; i <= nf; i++)
            c += 1;

        Console.WriteLine();
        Console.WriteLine("Cantidad: " + c);
    }
}

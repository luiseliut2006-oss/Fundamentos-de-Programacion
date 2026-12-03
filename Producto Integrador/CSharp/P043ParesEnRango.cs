// Problema 43
// Cantidad de pares en un rango.
using System;

class P043ParesEnRango
{
    static void Main()
    {
        int i, ni, nf, cp = 0;

        Console.Write("Num. Inicial: ");
        ni = int.Parse(Console.ReadLine());
        Console.Write("Num. Final: ");
        nf = int.Parse(Console.ReadLine());

        i = ni + 1;
        while (i < nf)
        {
            if (i % 2 == 0)
                cp += 1;
            i++;
        }

        Console.WriteLine();
        Console.WriteLine("Cant. Pares: " + cp);
    }
}

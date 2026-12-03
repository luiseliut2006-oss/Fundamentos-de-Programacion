// Problema 58
// Cantidad de pares en un rango (for)
using System;

class P058ParesRangoPara
{
    static void Main()
    {
        int i, ni, nf, cp = 0;

        Console.Write("Num. Inicial: ");
        ni = int.Parse(Console.ReadLine());
        Console.Write("Num. Final: ");
        nf = int.Parse(Console.ReadLine());

        ni = ni + 1;
        nf = nf - 1;
        for (i = ni; i <= nf; i++)
        {
            if (i % 2 == 0)
                cp += 1;
        }

        Console.WriteLine();
        Console.WriteLine("Cant. Pares: " + cp);
    }
}

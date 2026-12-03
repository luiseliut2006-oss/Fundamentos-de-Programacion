// Problema 65
// Positivos y negativos en un rango.
using System;

class P065PositivosNegativos
{
    static void Main()
    {
        int ni, nf, cp = 0, cn = 0, i;

        Console.Write("Num. Inicial: ");
        ni = int.Parse(Console.ReadLine());
        Console.Write("Num. Final: ");
        nf = int.Parse(Console.ReadLine());

        for (i = ni; i <= nf; i++)
        {
            if (i != 0)
            {
                if (i < 0)
                    cn += 1;
                else
                    cp += 1;
            }
        }

        Console.WriteLine();
        Console.WriteLine("Cant. Positivo: " + cp);
        Console.WriteLine("Cant. Negativo: " + cn);
    }
}

// Problema 72
// El mayor de 5 numeros.
using System;

class P072MayorVector
{
    static void Main()
    {
        int m = 0, i;
        int[] n = new int[5];

        for (i = 0; i < 5; i++)
        {
            Console.Write("Numero " + (i + 1) + ": ");
            n[i] = int.Parse(Console.ReadLine());
        }

        for (i = 0; i <= 4; i++)
        {
            if (n[i] > m)
                m = n[i];
        }

        Console.WriteLine();
        Console.WriteLine("Mayor: " + m);
    }
}

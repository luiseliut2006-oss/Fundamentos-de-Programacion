// Problema 73
// Cuantos de 5 numeros son multiplos del divisor.
using System;

class P073MultiplosVector
{
    static void Main()
    {
        int d, i, c = 0;
        int[] n = new int[5];

        for (i = 0; i < 5; i++)
        {
            Console.Write("Numero " + (i + 1) + ": ");
            n[i] = int.Parse(Console.ReadLine());
        }
        Console.Write("Divisor: ");
        d = int.Parse(Console.ReadLine());

        for (i = 0; i <= 4; i++)
        {
            if (n[i] % d == 0)
                c += 1;
        }

        Console.WriteLine();
        Console.WriteLine("Cantidad: " + c);
    }
}

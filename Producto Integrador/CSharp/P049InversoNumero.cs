// Problema 49
// Inverso de un numero.
using System;

class P049InversoNumero
{
    static void Main()
    {
        int d, n, i = 0;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        while (n > 0)
        {
            d = n % 10;
            n = n / 10;
            i = i * 10 + d;
        }

        Console.WriteLine();
        Console.WriteLine("Inverso: " + i);
    }
}

// Problema 47
// Digito mayor.
using System;

class P047DigitoMayor
{
    static void Main()
    {
        int d, m = 0, n;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        while (n > 0)
        {
            d = n % 10;
            if (d > m)
                m = d;
            n /= 10;
        }

        Console.WriteLine();
        Console.WriteLine("Digito mayor: " + m);
    }
}

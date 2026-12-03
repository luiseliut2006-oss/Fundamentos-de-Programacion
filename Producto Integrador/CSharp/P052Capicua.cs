// Problema 52
// Numero capicua.
using System;

class P052Capicua
{
    static void Main()
    {
        int n, i = 0, d, t;
        string r;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        t = n;
        while (t > 0)
        {
            d = t % 10;
            t = t / 10;
            i = i * 10 + d;
        }

        if (n == i)
            r = "ES CAPICUA";
        else
            r = "NO ES CAPICUA";

        Console.WriteLine();
        Console.WriteLine("Resultado: " + r);
    }
}

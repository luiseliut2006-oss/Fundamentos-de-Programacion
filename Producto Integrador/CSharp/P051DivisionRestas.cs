// Problema 51
// Division con restas sucesivas.
using System;

class P051DivisionRestas
{
    static void Main()
    {
        int n, d, c = 0, r;

        Console.Write("Numerador: ");
        n = int.Parse(Console.ReadLine());
        Console.Write("Denominador: ");
        d = int.Parse(Console.ReadLine());

        while (n >= d)
        {
            n -= d;
            c++;
        }
        r = n;

        Console.WriteLine();
        Console.WriteLine("Cociente: " + c);
        Console.WriteLine("Residuo: " + r);
    }
}

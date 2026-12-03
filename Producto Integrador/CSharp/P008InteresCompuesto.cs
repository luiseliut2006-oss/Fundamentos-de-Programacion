// Problema 8
// Interes compuesto  M = (1 + r%)^t * C ,  I = M - C
using System;

class P008InteresCompuesto
{
    static void Main()
    {
        double c, r, t, i, m;

        Console.Write("Capital: ");
        c = double.Parse(Console.ReadLine());
        Console.Write("Tasa de interes: ");
        r = double.Parse(Console.ReadLine());
        Console.Write("Tiempo: ");
        t = double.Parse(Console.ReadLine());

        m = Math.Pow(1 + r / 100, t) * c;
        i = m - c;

        Console.WriteLine();
        Console.WriteLine("Interes: " + Math.Round(i, 2));
        Console.WriteLine("Monto: " + Math.Round(m, 2));
    }
}

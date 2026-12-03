// Problema 24
// Raices reales de ax^2 + bx + c = 0
using System;

class P024EcuacionSegundoGrado
{
    static void Main()
    {
        double a, b, c, d, x1, x2;

        Console.Write("a: ");
        a = double.Parse(Console.ReadLine());
        Console.Write("b: ");
        b = double.Parse(Console.ReadLine());
        Console.Write("c: ");
        c = double.Parse(Console.ReadLine());

        d = Math.Pow(b, 2) - 4 * a * c;

        if (a != 0 && d >= 0)
        {
            x1 = (-b + Math.Sqrt(d)) / (2 * a);
            x2 = (-b - Math.Sqrt(d)) / (2 * a);
        }
        else
        {
            x1 = 0;
            x2 = 0;
        }

        Console.WriteLine();
        Console.WriteLine("x1: " + x1);
        Console.WriteLine("x2: " + x2);
    }
}

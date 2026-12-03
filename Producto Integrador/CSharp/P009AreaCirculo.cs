// Problema 9
// Area del circulo A = PI * r^2
using System;

class P009AreaCirculo
{
    static void Main()
    {
        const double PI = 3.14159;
        double a, r;

        Console.Write("Radio: ");
        r = double.Parse(Console.ReadLine());

        a = PI * Math.Pow(r, 2);

        Console.WriteLine();
        Console.WriteLine("Area: " + Math.Round(a, 4));
    }
}

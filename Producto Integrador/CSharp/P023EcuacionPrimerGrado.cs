// Problema 23
// Resolver ax + b = 0
using System;

class P023EcuacionPrimerGrado
{
    static void Main()
    {
        double a, b, x;

        Console.Write("a: ");
        a = double.Parse(Console.ReadLine());
        Console.Write("b: ");
        b = double.Parse(Console.ReadLine());

        if (a != 0)
            x = -b / a;
        else
            x = 0;

        Console.WriteLine();
        Console.WriteLine("x: " + x);
    }
}

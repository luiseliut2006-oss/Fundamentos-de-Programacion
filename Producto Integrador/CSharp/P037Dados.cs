// Problema 37
// Premio segun cuantos seis salieron en 3 dados.
using System;

class P037Dados
{
    static void Main()
    {
        int d1, d2, d3;
        string p;

        Console.Write("Dado 1: ");
        d1 = int.Parse(Console.ReadLine());
        Console.Write("Dado 2: ");
        d2 = int.Parse(Console.ReadLine());
        Console.Write("Dado 3: ");
        d3 = int.Parse(Console.ReadLine());

        if (d1 == 6 && d2 == 6 && d3 == 6)
            p = "ORO";
        else if ((d1 == 6 && d2 == 6) || (d1 == 6 && d3 == 6) || (d2 == 6 && d3 == 6))
            p = "PLATA";
        else if (d1 == 6 || d2 == 6 || d3 == 6)
            p = "BRONCE";
        else
            p = "PERDIO";

        Console.WriteLine();
        Console.WriteLine("Premio: " + p);
    }
}

// Problema 5
// Raiz n-esima de a.
using System;

class P005Radicacion
{
    static void Main()
    {
        int a, n, r;

        Console.Write("a: ");
        a = int.Parse(Console.ReadLine());
        Console.Write("n: ");
        n = int.Parse(Console.ReadLine());

        // el + 0.0000001 es por si Pow da 3.99999 en vez de 4
        r = (int)(Math.Pow(a, 1.0 / n) + 0.0000001);

        Console.WriteLine();
        Console.WriteLine("Radicacion: " + r);
    }
}

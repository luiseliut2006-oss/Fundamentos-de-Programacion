// Problema 92
// Codigo: primera + tercera + ultima letra + longitud
using System;

class P092CodigoNombre
{
    static void Main()
    {
        string p, t, u, n, c, l;

        Console.Write("Nombre: ");
        n = Console.ReadLine();

        p = n.Substring(0, 1);
        t = n.Substring(2, 1);
        u = n.Substring(n.Length - 1, 1);
        l = n.Length.ToString();

        c = p + t + u + l;

        Console.WriteLine();
        Console.WriteLine("Codigo: " + c);
    }
}

// Problema 91
// N primeros caracteres de un nombre.
using System;

class P091PrimerosCaracteres
{
    static void Main()
    {
        string n, r;
        int c;

        Console.Write("Nombre: ");
        n = Console.ReadLine();
        Console.Write("Cantidad: ");
        c = int.Parse(Console.ReadLine());

        r = n.Substring(0, c);

        Console.WriteLine();
        Console.WriteLine("Respuesta: " + r);
    }
}

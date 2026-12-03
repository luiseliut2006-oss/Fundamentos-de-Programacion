// Problema 88
// Codigo ASCII de un caracter.
using System;

class P088CodigoAscii
{
    static void Main()
    {
        char c;
        int a;

        Console.Write("Caracter: ");
        c = Console.ReadLine()[0];

        a = (int)c;

        Console.WriteLine();
        Console.WriteLine("ASCII: " + a);
    }
}

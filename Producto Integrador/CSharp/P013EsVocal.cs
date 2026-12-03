// Problema 13
// Dado un caracter ver si es vocal.
using System;

class P013EsVocal
{
    static void Main()
    {
        char c;
        string r;

        Console.Write("Caracter: ");
        c = Console.ReadLine()[0];

        r = "NO ES VOCAL";
        if (c == 'a' || c == 'A')
            r = "ES VOCAL";
        if (c == 'e' || c == 'E')
            r = "ES VOCAL";
        if (c == 'i' || c == 'I')
            r = "ES VOCAL";
        if (c == 'o' || c == 'O')
            r = "ES VOCAL";
        if (c == 'u' || c == 'U')
            r = "ES VOCAL";

        Console.WriteLine();
        Console.WriteLine("Resultado: " + r);
    }
}

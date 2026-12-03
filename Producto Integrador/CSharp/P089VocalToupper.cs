// Problema 89
// Letra vocal (pasandola a mayuscula).
using System;

class P089VocalToupper
{
    static void Main()
    {
        char l;
        string r;

        Console.Write("Letra: ");
        l = Console.ReadLine()[0];
        l = char.ToUpper(l);

        if (l == 'A')
            r = "ES VOCAL";
        else if (l == 'E')
            r = "ES VOCAL";
        else if (l == 'I')
            r = "ES VOCAL";
        else if (l == 'O')
            r = "ES VOCAL";
        else if (l == 'U')
            r = "ES VOCAL";
        else
            r = "NO ES VOCAL";

        Console.WriteLine();
        Console.WriteLine("Respuesta: " + r);
    }
}

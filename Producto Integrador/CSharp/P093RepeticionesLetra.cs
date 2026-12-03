// Problema 93
// Cuantas veces aparece una letra en una frase.
using System;

class P093RepeticionesLetra
{
    static void Main()
    {
        string f, l;
        int c = 0, i;

        Console.Write("Frase: ");
        f = Console.ReadLine();
        Console.Write("Letra: ");
        l = Console.ReadLine();

        for (i = 0; i <= f.Length - 1; i++)
        {
            if (char.ToUpper(f[i]) == char.ToUpper(l[0]))
                c++;
        }

        Console.WriteLine();
        Console.WriteLine("Cantidad: " + c);
    }
}

// Problema 94
// Frase sin espacios.
using System;

class P094QuitarEspacios
{
    static void Main()
    {
        string f1, f2 = "", t;
        int i, p;

        Console.Write("Frase: ");
        f1 = Console.ReadLine();

        p = 0;
        for (i = 0; i < f1.Length; i++)
        {
            if (f1.Substring(i, 1) == " ")
            {
                t = f1.Substring(p, i - p);
                p = i + 1;
                f2 = f2 + t;
            }
        }
        t = f1.Substring(p, i - p);
        f2 = f2 + t;

        Console.WriteLine();
        Console.WriteLine("Frase sin espacios: " + f2);
    }
}

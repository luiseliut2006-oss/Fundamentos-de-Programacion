// Problema 95
// Cambiar los espacios por *
using System;

class P095EspaciosAsterisco
{
    static void Main()
    {
        string f1, f2 = "", c;
        int i;

        Console.Write("Frase: ");
        f1 = Console.ReadLine();

        for (i = 0; i <= f1.Length - 1; i++)
        {
            c = f1.Substring(i, 1);
            if (c == " ")
                c = "*";
            f2 += c;
        }

        Console.WriteLine();
        Console.WriteLine("Frase encriptada: " + f2);
    }
}

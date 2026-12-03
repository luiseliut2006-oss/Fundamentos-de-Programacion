// Problema 63
// Numeros amigos (for)
using System;

class P063AmigosPara
{
    static void Main()
    {
        int i, n1, n2, s1 = 0, s2 = 0;
        string r;

        Console.Write("Numero 1: ");
        n1 = int.Parse(Console.ReadLine());
        Console.Write("Numero 2: ");
        n2 = int.Parse(Console.ReadLine());

        for (i = 1; i <= n1 / 2; i++)
        {
            if (n1 % i == 0)
                s1 += i;
        }
        for (i = 1; i <= n2 / 2; i++)
        {
            if (n2 % i == 0)
                s2 += i;
        }

        if (n1 == s2 && n2 == s1)
            r = "SON AMIGOS";
        else
            r = "NO SON AMIGOS";

        Console.WriteLine();
        Console.WriteLine("Resultado: " + r);
    }
}

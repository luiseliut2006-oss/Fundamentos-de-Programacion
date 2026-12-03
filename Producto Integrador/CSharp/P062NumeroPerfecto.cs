// Problema 62
// Numero perfecto.
using System;

class P062NumeroPerfecto
{
    static void Main()
    {
        int n, s = 0, i;
        string r;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        for (i = 1; i <= n / 2; i++)
        {
            if (n % i == 0)
                s += i;
        }

        if (n == s)
            r = "PERFECTO";
        else
            r = "NO ES PERFECTO";

        Console.WriteLine();
        Console.WriteLine("Resultado: " + r);
    }
}

// Problema 68
// Numero primo (for)
using System;

class P068PrimoPara
{
    static void Main()
    {
        int n, i;
        bool flag;
        string r;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        flag = true;
        for (i = 2; i <= n / 2; i++)
        {
            if (n % i == 0)
            {
                flag = false;
                break;
            }
        }

        if (flag)
            r = "ES PRIMO";
        else
            r = "NO ES PRIMO";

        Console.WriteLine();
        Console.WriteLine("Respuesta: " + r);
    }
}

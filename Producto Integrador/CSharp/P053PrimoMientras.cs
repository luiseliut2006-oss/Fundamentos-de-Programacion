// Problema 53
// Numero primo (while)
using System;

class P053PrimoMientras
{
    static void Main()
    {
        int n, i;
        bool flag;
        string r;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        flag = true;
        i = 2;
        while (i <= n / 2)
        {
            if (n % i == 0)
            {
                flag = false;
                break;
            }
            i++;
        }

        if (flag)
            r = "ES PRIMO";
        else
            r = "NO ES PRIMO";

        Console.WriteLine();
        Console.WriteLine("Respuesta: " + r);
    }
}

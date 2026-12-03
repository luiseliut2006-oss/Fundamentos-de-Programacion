// Problema 54
// Ver si un numero pertenece a una base.
using System;

class P054NumeroBase
{
    static void Main()
    {
        int n, b, d;
        bool flag;
        string r;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());
        Console.Write("Base: ");
        b = int.Parse(Console.ReadLine());

        flag = true;
        while (n > 0)
        {
            d = n % 10;
            n /= 10;
            if (d >= b)
            {
                flag = false;
                break;
            }
        }

        if (flag)
            r = "BASE CORRECTA";
        else
            r = "BASE INCORRECTA";

        Console.WriteLine();
        Console.WriteLine("Resultado: " + r);
    }
}

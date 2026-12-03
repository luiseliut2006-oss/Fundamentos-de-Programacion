// Problema 69
// Cantidad de primos en los primeros N numeros.
using System;

class P069CantidadPrimos
{
    static void Main()
    {
        int n, c = 0, i, j;
        bool flag;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        for (i = 2; i <= n; i++)
        {
            flag = true;
            for (j = 2; j <= i / 2; j++)
            {
                if (i % j == 0)
                {
                    flag = false;
                    break;
                }
            }
            if (flag)
                c += 1;
        }

        Console.WriteLine();
        Console.WriteLine("Cantidad: " + c);
    }
}

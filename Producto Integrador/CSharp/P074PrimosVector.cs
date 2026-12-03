// Problema 74
// Cuantos primos hay en 5 numeros.
using System;

class P074PrimosVector
{
    static void Main()
    {
        int c = 0, i, j;
        bool flag;
        int[] n = new int[5];

        for (i = 0; i < 5; i++)
        {
            Console.Write("Numero " + (i + 1) + ": ");
            n[i] = int.Parse(Console.ReadLine());
        }

        for (i = 0; i <= 4; i++)
        {
            flag = true;
            for (j = 2; j <= n[i] / 2; j++)
            {
                if (n[i] % j == 0)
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

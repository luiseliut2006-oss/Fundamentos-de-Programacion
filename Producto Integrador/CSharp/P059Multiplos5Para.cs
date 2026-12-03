// Problema 59
// Multiplos de 5 (for de 5 en 5)
using System;

class P059Multiplos5Para
{
    static void Main()
    {
        int i, n, c = 0;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        for (i = 5; i <= n; i += 5)
            c += 1;

        Console.WriteLine();
        Console.WriteLine("Cantidad: " + c);
    }
}

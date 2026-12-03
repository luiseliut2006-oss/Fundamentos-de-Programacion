// Problema 11
// El mayor de dos numeros diferentes.
using System;

class P011MayorDeDos
{
    static void Main()
    {
        int n1, n2, m = 0;

        Console.Write("Numero 1: ");
        n1 = int.Parse(Console.ReadLine());
        Console.Write("Numero 2: ");
        n2 = int.Parse(Console.ReadLine());

        if (n1 > n2)
            m = n1;
        if (n2 > n1)
            m = n2;

        Console.WriteLine();
        Console.WriteLine("Mayor: " + m);
    }
}

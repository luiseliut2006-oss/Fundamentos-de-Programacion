// Problema 16
// El mayor de tres numeros (if anidados).
using System;

class P016MayorDeTres
{
    static void Main()
    {
        int n1, n2, n3, m;

        Console.Write("Numero 1: ");
        n1 = int.Parse(Console.ReadLine());
        Console.Write("Numero 2: ");
        n2 = int.Parse(Console.ReadLine());
        Console.Write("Numero 3: ");
        n3 = int.Parse(Console.ReadLine());

        if (n1 > n2)
        {
            if (n1 > n3)
                m = n1;
            else
                m = n3;
        }
        else
        {
            if (n2 > n3)
                m = n2;
            else
                m = n3;
        }

        Console.WriteLine();
        Console.WriteLine("Mayor: " + m);
    }
}

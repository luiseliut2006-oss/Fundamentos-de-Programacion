// Problema 97
// Mayor con una funcion.
using System;

class P097FuncionMayor
{
    static int Mayor(int n1, int n2)
    {
        int m = 0;
        if (n1 > n2)
            m = n1;
        if (n2 > n1)
            m = n2;
        return m;
    }

    static void Main()
    {
        int n1, n2, m;

        Console.Write("Numero 1: ");
        n1 = int.Parse(Console.ReadLine());
        Console.Write("Numero 2: ");
        n2 = int.Parse(Console.ReadLine());

        m = Mayor(n1, n2);

        Console.WriteLine();
        Console.WriteLine("Mayor: " + m);
    }
}

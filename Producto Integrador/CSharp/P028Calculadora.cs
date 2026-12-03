// Problema 28
// Operacion segun operador. Si divide entre 0 da 0.
using System;

class P028Calculadora
{
    static void Main()
    {
        int n1, n2, r = 0;
        char op;

        Console.Write("Operacion: ");
        op = Console.ReadLine()[0];
        Console.Write("Numero 1: ");
        n1 = int.Parse(Console.ReadLine());
        Console.Write("Numero 2: ");
        n2 = int.Parse(Console.ReadLine());

        if (op == '+')
            r = n1 + n2;
        else if (op == '-')
            r = n1 - n2;
        else if (op == '*')
            r = n1 * n2;
        else if (op == '/')
        {
            if (n2 != 0)
                r = n1 / n2;
            else
                r = 0;
        }

        Console.WriteLine();
        Console.WriteLine("Resultado: " + r);
    }
}

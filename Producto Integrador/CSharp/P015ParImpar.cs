// Problema 15
// Par o impar.
using System;

class P015ParImpar
{
    static void Main()
    {
        int n;
        string r;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        if (n % 2 == 0)
            r = "PAR";
        else
            r = "IMPAR";

        Console.WriteLine();
        Console.WriteLine("Resultado: " + r);
    }
}

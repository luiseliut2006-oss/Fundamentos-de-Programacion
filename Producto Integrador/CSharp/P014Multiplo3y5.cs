// Problema 14
// Multiplo de 3 y 5.
using System;

class P014Multiplo3y5
{
    static void Main()
    {
        int n;
        string r;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        if (n % 3 == 0 && n % 5 == 0)
            r = "SI ES MULTIPLO DE 3 Y 5";
        else
            r = "NO ES MULTIPLO DE 3 Y 5";

        Console.WriteLine();
        Console.WriteLine("Resultado: " + r);
    }
}

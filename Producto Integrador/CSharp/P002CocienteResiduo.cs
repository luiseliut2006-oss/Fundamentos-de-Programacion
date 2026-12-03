// Problema 2
// Hallar el cociente y el residuo de dos numeros enteros.
using System;

class P002CocienteResiduo
{
    static void Main()
    {
        int n1, n2, c, r;

        Console.Write("Numero 1: ");
        n1 = int.Parse(Console.ReadLine());
        Console.Write("Numero 2: ");
        n2 = int.Parse(Console.ReadLine());

        c = n1 / n2;
        r = n1 % n2;

        Console.WriteLine();
        Console.WriteLine("Cociente: " + c);
        Console.WriteLine("Residuo: " + r);
    }
}

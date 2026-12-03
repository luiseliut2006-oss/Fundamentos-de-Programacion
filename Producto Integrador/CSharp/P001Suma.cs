// Problema 1
// Dados dos numeros enteros, hallar la suma.
using System;

class P001Suma
{
    static void Main()
    {
        int n1, n2, s;

        Console.Write("Numero 1: ");
        n1 = int.Parse(Console.ReadLine());
        Console.Write("Numero 2: ");
        n2 = int.Parse(Console.ReadLine());

        s = n1 + n2;

        Console.WriteLine();
        Console.WriteLine("Suma: " + s);
    }
}

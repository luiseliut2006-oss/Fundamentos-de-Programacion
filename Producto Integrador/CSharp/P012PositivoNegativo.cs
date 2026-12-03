// Problema 12
// Positivo, negativo o neutro.
using System;

class P012PositivoNegativo
{
    static void Main()
    {
        int n;
        string r = "";

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        if (n > 0)
            r = "POSITIVO";
        if (n < 0)
            r = "NEGATIVO";
        if (n == 0)
            r = "NEUTRO";

        Console.WriteLine();
        Console.WriteLine("Resultado: " + r);
    }
}

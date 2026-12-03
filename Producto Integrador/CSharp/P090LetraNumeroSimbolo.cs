// Problema 90
// Letra, numero o simbolo segun el ASCII.
using System;

class P090LetraNumeroSimbolo
{
    static void Main()
    {
        char c;
        string r;
        int a;

        Console.Write("Caracter: ");
        c = Console.ReadLine()[0];

        a = (int)char.ToUpper(c);

        if (a >= 48 && a <= 57)
            r = "ES NUMERO";
        else if (a >= 65 && a <= 90)
            r = "ES LETRA";
        else
            r = "ES SIMBOLO";

        Console.WriteLine();
        Console.WriteLine("Resultado: " + r);
    }
}

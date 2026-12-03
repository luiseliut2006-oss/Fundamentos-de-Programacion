// Problema 21
// Tipo de clima segun la temperatura.
using System;

class P021TipoClima
{
    static void Main()
    {
        int t;
        string c;

        Console.Write("Temperatura: ");
        t = int.Parse(Console.ReadLine());

        if (t < 10)
            c = "FRIO";
        else if (t >= 10 && t <= 20)
            c = "NUBLADO";
        else if (t >= 21 && t <= 30)
            c = "CALOR";
        else
            c = "TROPICAL";

        Console.WriteLine();
        Console.WriteLine("Clima: " + c);
    }
}

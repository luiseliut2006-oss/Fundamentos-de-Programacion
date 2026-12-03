// Problema 34
// Pago de admision segun colegio y nivel social.
using System;

class P034PagoAdmision
{
    static void Main()
    {
        char c, n;
        int mp = 0;

        Console.Write("Colegio: ");
        c = char.ToUpper(Console.ReadLine()[0]);
        Console.Write("Nivel: ");
        n = char.ToUpper(Console.ReadLine()[0]);

        if (c == 'N')
        {
            if (n == 'A')
                mp = 300;
            else if (n == 'B')
                mp = 200;
            else if (n == 'C')
                mp = 100;
        }
        else if (c == 'P')
        {
            if (n == 'A')
                mp = 400;
            else if (n == 'B')
                mp = 300;
            else if (n == 'C')
                mp = 200;
        }

        Console.WriteLine();
        Console.WriteLine("Monto a pagar: " + mp);
    }
}

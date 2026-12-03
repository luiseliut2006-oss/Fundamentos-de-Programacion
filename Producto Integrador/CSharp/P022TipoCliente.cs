// Problema 22
// Descuento o recargo segun tipo de cliente y forma de pago.
using System;

class P022TipoCliente
{
    static void Main()
    {
        const double DESC_G = 0.15;
        const double DESC_A = 0.2;
        const double REC_G = 0.1;
        const double REC_A = 0.05;
        double mc, m, tp;
        char tc, fp;
        string r;

        Console.Write("Monto de compra: ");
        mc = double.Parse(Console.ReadLine());
        Console.Write("Tipo de cliente: ");
        tc = char.ToUpper(Console.ReadLine()[0]);
        Console.Write("Forma de pago: ");
        fp = char.ToUpper(Console.ReadLine()[0]);

        if (tc == 'G')
        {
            if (fp == 'C')
            {
                m = mc * DESC_G;
                tp = mc - m;
                r = "DESCUENTO 15%";
            }
            else
            {
                m = mc * REC_G;
                tp = mc + m;
                r = "RECARGO 10%";
            }
        }
        else
        {
            if (fp == 'C')
            {
                m = mc * DESC_A;
                tp = mc - m;
                r = "DESCUENTO 20%";
            }
            else
            {
                m = mc * REC_A;
                tp = mc + m;
                r = "RECARGO 5%";
            }
        }

        Console.WriteLine();
        Console.WriteLine(r + ": " + m);
        Console.WriteLine("Total a pagar: " + tp);
    }
}

// Problema 3
// Dado el valor de venta, hallar el IGV (19%) y el precio de venta.
using System;

class P003Igv
{
    static void Main()
    {
        double vv, igv, pv;

        Console.Write("Valor de venta: ");
        vv = double.Parse(Console.ReadLine());

        igv = vv * 0.19;
        pv = vv + igv;

        Console.WriteLine();
        Console.WriteLine("IGV: " + Math.Round(igv, 2));
        Console.WriteLine("Precio de venta: " + Math.Round(pv, 2));
    }
}

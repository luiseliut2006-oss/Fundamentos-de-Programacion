// Problema 19
// Descuento 10% hasta S/.100, 20% si es mayor, IGV 19%.
using System;

class P019DescuentoRestaurante
{
    static void Main()
    {
        const double D1 = 0.1;
        const double D2 = 0.2;
        const double IGV = 0.19;
        double c, m_d, m_igv, p;

        Console.Write("Consumo: ");
        c = double.Parse(Console.ReadLine());

        if (c <= 100)
            m_d = c * D1;
        else
            m_d = c * D2;

        m_igv = (c - m_d) * IGV;
        p = c - m_d + m_igv;

        Console.WriteLine();
        Console.WriteLine("Monto descuento: " + Math.Round(m_d, 2));
        Console.WriteLine("Impuesto IGV: " + Math.Round(m_igv, 2));
        Console.WriteLine("Importe a pagar: " + Math.Round(p, 2));
    }
}

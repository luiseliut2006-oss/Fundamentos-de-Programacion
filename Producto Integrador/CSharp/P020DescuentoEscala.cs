// Problema 20
// Descuento por escala (10%, 20%, 30%) mas IGV.
using System;

class P020DescuentoEscala
{
    static void Main()
    {
        const double D1 = 0.1;
        const double D2 = 0.2;
        const double D3 = 0.3;
        const double IGV = 0.19;
        double c, m_d, m_igv, p;

        Console.Write("Consumo: ");
        c = double.Parse(Console.ReadLine());

        if (c > 200)
            m_d = c * D3;
        else if (c > 100)
            m_d = c * D2;
        else
            m_d = c * D1;

        m_igv = (c - m_d) * IGV;
        p = c - m_d + m_igv;

        Console.WriteLine();
        Console.WriteLine("Monto descuento: " + Math.Round(m_d, 2));
        Console.WriteLine("Impuesto IGV: " + Math.Round(m_igv, 2));
        Console.WriteLine("Importe a pagar: " + Math.Round(p, 2));
    }
}

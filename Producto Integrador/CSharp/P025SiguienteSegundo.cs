// Problema 25
// Hora del siguiente segundo.
using System;

class P025SiguienteSegundo
{
    static void Main()
    {
        int h, m, s;

        Console.Write("Hora: ");
        h = int.Parse(Console.ReadLine());
        Console.Write("Minuto: ");
        m = int.Parse(Console.ReadLine());
        Console.Write("Segundo: ");
        s = int.Parse(Console.ReadLine());

        s += 1;
        if (s == 60)
        {
            s = 0;
            m += 1;
            if (m == 60)
            {
                m = 0;
                h += 1;
                if (h == 24)
                    h = 0;
            }
        }

        Console.WriteLine();
        Console.WriteLine("Hora: " + h);
        Console.WriteLine("Minuto: " + m);
        Console.WriteLine("Segundo: " + s);
    }
}

// Problema 10
// Segundos a horas, minutos y segundos.
using System;

class P010ConvertirSegundos
{
    static void Main()
    {
        const int HORA = 3600;
        const int MINUTO = 60;
        int t, h, m, s;

        Console.Write("Tiempo en segundos: ");
        t = int.Parse(Console.ReadLine());

        h = t / HORA;
        t = t % HORA;
        m = t / MINUTO;
        s = t % MINUTO;

        Console.WriteLine();
        Console.WriteLine("Hora: " + h);
        Console.WriteLine("Minuto: " + m);
        Console.WriteLine("Segundo: " + s);
    }
}

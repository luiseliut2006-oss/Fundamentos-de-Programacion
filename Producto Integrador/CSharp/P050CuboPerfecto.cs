// Problema 50
// Cubo perfecto (armstrong)
using System;

class P050CuboPerfecto
{
    static void Main()
    {
        int t, d, s = 0, n;
        string r;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        t = n;
        while (t > 0)
        {
            d = t % 10;
            t /= 10;
            s = s + (int)Math.Pow(d, 3);
        }

        if (n == s)
            r = "CUBO PERFECTO";
        else
            r = "NO ES CUBO PERFECTO";

        Console.WriteLine();
        Console.WriteLine("Resultado: " + r);
    }
}

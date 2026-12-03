// Problema 30
// Mes -> estacion
using System;

class P030EstacionPorMes
{
    static void Main()
    {
        int m;
        string e = "";

        Console.Write("Mes: ");
        m = int.Parse(Console.ReadLine());

        switch (m)
        {
            case 1:
            case 2:
            case 3:
                e = "VERANO";
                break;
            case 4:
            case 5:
            case 6:
                e = "OTOÑO";
                break;
            case 7:
            case 8:
            case 9:
                e = "INVIERNO";
                break;
            case 10:
            case 11:
            case 12:
                e = "PRIMAVERA";
                break;
        }

        Console.WriteLine();
        Console.WriteLine("Estacion: " + e);
    }
}

// Problema 26
// Numero 1-4 -> estacion
using System;

class P026EstacionNumero
{
    static void Main()
    {
        int n;
        string e = "";

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        switch (n)
        {
            case 1:
                e = "VERANO";
                break;
            case 2:
                e = "OTOÑO";
                break;
            case 3:
                e = "INVIERNO";
                break;
            case 4:
                e = "PRIMAVERA";
                break;
        }

        Console.WriteLine();
        Console.WriteLine("Estacion: " + e);
    }
}

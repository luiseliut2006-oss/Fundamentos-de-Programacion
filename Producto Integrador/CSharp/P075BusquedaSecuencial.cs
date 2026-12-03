// Problema 75
// Busqueda secuencial en 7 numeros.
using System;

class P075BusquedaSecuencial
{
    static void Main()
    {
        int nb, p, i;
        string r;
        int[] n = new int[7];

        for (i = 0; i < 7; i++)
        {
            Console.Write("Numero " + (i + 1) + ": ");
            n[i] = int.Parse(Console.ReadLine());
        }
        Console.Write("Numero a buscar: ");
        nb = int.Parse(Console.ReadLine());

        r = "NO EXISTE";
        p = -1;
        for (i = 0; i <= 6; i++)
        {
            if (n[i] == nb)
            {
                r = "EXISTE";
                p = i;
                break;
            }
        }

        Console.WriteLine();
        Console.WriteLine("Respuesta: " + r);
        Console.WriteLine("Posicion: " + p);
    }
}

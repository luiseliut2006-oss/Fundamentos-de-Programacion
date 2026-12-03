// Problema 46
// Cantidad de digitos pares.
using System;

class P046DigitosPares
{
    static void Main()
    {
        int d, c = 0, n;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        while (n > 0)
        {
            d = n % 10;
            if (d % 2 == 0)
                c += 1;
            n /= 10;
        }

        Console.WriteLine();
        Console.WriteLine("Cant. Digitos pares: " + c);
    }
}

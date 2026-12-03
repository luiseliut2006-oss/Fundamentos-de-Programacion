// Problema 45
// Cantidad de digitos.
using System;

class P045CantidadDigitos
{
    static void Main()
    {
        int n, c = 0;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        while (n > 0)
        {
            n = n / 10;
            c += 1;
        }

        Console.WriteLine();
        Console.WriteLine("Cant. Digitos: " + c);
    }
}

// Problema 6
// Numero de 5 digitos en orden inverso.
using System;

class P006Inverso5Digitos
{
    static void Main()
    {
        int n, ni, r;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        r = n % 10;
        n = n / 10;
        ni = r * 10;

        r = n % 10;
        n = n / 10;
        ni = (ni + r) * 10;

        r = n % 10;
        n = n / 10;
        ni = (ni + r) * 10;

        r = n % 10;
        n = n / 10;
        ni = (ni + r) * 10;

        ni = ni + n;

        Console.WriteLine();
        Console.WriteLine("Inverso: " + ni);
    }
}

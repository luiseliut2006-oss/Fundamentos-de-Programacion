// Problema 99
// Cantidad de digitos con una funcion.
using System;

class P099FuncionDigitos
{
    static int CantidadDigitos(int num)
    {
        int c = 0;
        while (num > 0)
        {
            num = num / 10;
            c += 1;
        }
        return c;
    }

    static void Main()
    {
        int n, c;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        c = CantidadDigitos(n);

        Console.WriteLine();
        Console.WriteLine("Cant. Digitos: " + c);
    }
}

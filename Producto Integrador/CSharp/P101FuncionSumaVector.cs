// Problema 101
// Suma de un arreglo con una funcion.
using System;

class P101FuncionSumaVector
{
    static int Sumar(int[] num)
    {
        int s = 0;
        for (int i = 0; i <= 4; i++)
            s += num[i];
        return s;
    }

    static void Main()
    {
        int s;
        int[] n = new int[5];

        for (int i = 0; i < 5; i++)
        {
            Console.Write("Numero " + (i + 1) + ": ");
            n[i] = int.Parse(Console.ReadLine());
        }

        s = Sumar(n);

        Console.WriteLine();
        Console.WriteLine("Suma: " + s);
    }
}

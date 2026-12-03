// Problema 96
// Suma con una funcion.
using System;

class P096FuncionSumar
{
    static int Sumar(int num1, int num2)
    {
        int s;
        s = num1 + num2;
        return s;
    }

    static void Main()
    {
        int n1, n2, s;

        Console.Write("Numero 1: ");
        n1 = int.Parse(Console.ReadLine());
        Console.Write("Numero 2: ");
        n2 = int.Parse(Console.ReadLine());

        s = Sumar(n1, n2);

        Console.WriteLine();
        Console.WriteLine("Suma: " + s);
    }
}

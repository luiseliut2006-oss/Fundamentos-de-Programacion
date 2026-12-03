// Problema 100
// Factorial con una funcion.
using System;

class P100FuncionFactorial
{
    static long Factorial(int num)
    {
        long f = 1;
        for (int i = 1; i <= num; i++)
            f *= i;
        return f;
    }

    static void Main()
    {
        int n;
        long f;

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        f = Factorial(n);

        Console.WriteLine();
        Console.WriteLine("Factorial: " + f);
    }
}

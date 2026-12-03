// Problema 98
// Par o impar con un procedimiento (parametro por referencia con ref).
using System;

class P098ProcedimientoParImpar
{
    static void ParImpar(int num, ref string res)
    {
        string r;
        if (num % 2 == 0)
            r = "PAR";
        else
            r = "IMPAR";
        res = r;
    }

    static void Main()
    {
        int n;
        string r = "";

        Console.Write("Numero: ");
        n = int.Parse(Console.ReadLine());

        ParImpar(n, ref r);

        Console.WriteLine();
        Console.WriteLine("Resultado: " + r);
    }
}

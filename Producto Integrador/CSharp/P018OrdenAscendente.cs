// Problema 18
// Tres numeros en orden ascendente.
using System;

class P018OrdenAscendente
{
    static void Main()
    {
        int n1, n2, n3, mayor, inter, menor;

        Console.Write("Numero 1: ");
        n1 = int.Parse(Console.ReadLine());
        Console.Write("Numero 2: ");
        n2 = int.Parse(Console.ReadLine());
        Console.Write("Numero 3: ");
        n3 = int.Parse(Console.ReadLine());

        if (n1 > n2 && n1 > n3)
            mayor = n1;
        else if (n2 > n1 && n2 > n3)
            mayor = n2;
        else
            mayor = n3;

        if (n1 < n2 && n1 < n3)
            menor = n1;
        else if (n2 < n1 && n2 < n3)
            menor = n2;
        else
            menor = n3;

        inter = (n1 + n2 + n3) - (mayor + menor);

        Console.WriteLine();
        Console.WriteLine("Mayor: " + mayor);
        Console.WriteLine("Intermedio: " + inter);
        Console.WriteLine("Menor: " + menor);
    }
}

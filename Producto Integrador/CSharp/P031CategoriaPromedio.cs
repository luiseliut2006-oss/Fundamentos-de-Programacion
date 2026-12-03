// Problema 31
// Promedio -> categoria
using System;

class P031CategoriaPromedio
{
    static void Main()
    {
        int p;
        string c = "";

        Console.Write("Promedio: ");
        p = int.Parse(Console.ReadLine());

        if (p >= 0 && p <= 5)
            c = "PESIMO";
        else if (p >= 6 && p <= 10)
            c = "MALO";
        else if (p >= 11 && p <= 14)
            c = "REGULAR";
        else if (p >= 15 && p <= 17)
            c = "BUENO";
        else if (p >= 18 && p <= 20)
            c = "EXCELENTE";

        Console.WriteLine();
        Console.WriteLine("Categoria: " + c);
    }
}

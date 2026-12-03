// Problema 86
// Cantidad de caracteres de un nombre.
using System;

class P086LongitudNombre
{
    static void Main()
    {
        string nom;
        int can;

        Console.Write("Nombre: ");
        nom = Console.ReadLine();

        can = nom.Length;

        Console.WriteLine();
        Console.WriteLine("Cantidad: " + can);
    }
}

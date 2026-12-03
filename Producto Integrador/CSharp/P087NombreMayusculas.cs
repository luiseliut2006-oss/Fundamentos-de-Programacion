// Problema 87
// Nombre y apellido en mayusculas separados por coma.
using System;

class P087NombreMayusculas
{
    static void Main()
    {
        string nom, ape, nomape;

        Console.Write("Nombre: ");
        nom = Console.ReadLine();
        Console.Write("Apellido: ");
        ape = Console.ReadLine();

        nomape = nom.ToUpper() + ", " + ape.ToUpper();

        Console.WriteLine();
        Console.WriteLine("Nombre y Apellido: " + nomape);
    }
}

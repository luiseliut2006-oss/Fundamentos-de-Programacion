// Problema 33
// Facultad segun el puntaje.
using System;

class P033FacultadPuntaje
{
    static void Main()
    {
        int p;
        string f;

        Console.Write("Puntaje: ");
        p = int.Parse(Console.ReadLine());

        if (p >= 70 && p <= 79)
            f = "ADMINISTRACION";
        else if (p >= 80 && p <= 89)
            f = "INDUSTRIAL";
        else if (p >= 90 && p <= 99)
            f = "ELECTRONICA";
        else if (p >= 100)
            f = "SISTEMAS";
        else
            f = "NINGUNA";

        Console.WriteLine();
        Console.WriteLine("Facultad: " + f);
    }
}

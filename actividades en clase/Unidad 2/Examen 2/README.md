# Segundo Parcial – Fundamentos de Programación 

Programas en **Java consola** para el Parcial 2.

| Archivo | Descripción |
|---|---|
| [`src/Problema1.java`](src/Problema1.java) | Problema 1 (70 pts): lee 10 productos en una matriz `String[10][4]` (código, nombre, precio, cantidad) y muestra stock total, productos agotados, mayor stock y código del producto con mayor stock. |
| [`src/Problema2.java`](src/Problema2.java) | Problema 2 (30 pts): menú principal del sistema POS "Tienda de Abarrotes La Pequeña" con arreglo de opciones, procedimiento `MostrarMenu(String opciones[])`, funciones de lectura y validación de opción vacía / fuera de rango. |
| [`datos_prueba.txt`](datos_prueba.txt) | Datos de ejemplo para el Problema 1. |
| [`video/ejecucion.mp4`](video/ejecucion.mp4) | Video de la ejecución de los dos programas. |
| [`capturas/`](capturas) | Capturas de pantalla de la ejecución. |

## Cómo compilar y ejecutar

```
javac -d bin src/*.java
java -cp bin Problema1
java -cp bin Problema2
```

Para probar el Problema 1 sin teclear los 40 datos:

```
java -cp bin Problema1 < datos_prueba.txt
```

## Video de ejecución

[Ver video de la ejecución](video/ejecucion.mp4)

## Capturas

### Problema 1 – Captura de datos
![Problema 1 captura](capturas/01_problema1_captura_datos.png)

### Problema 1 – Resultados
![Problema 1 resultados](capturas/02_problema1_resultados.png)

### Problema 2 – Validaciones (vacía, fuera de rango, no numérica)
![Problema 2 validaciones](capturas/03_problema2_validaciones.png)

### Problema 2 – Opciones y salida
![Problema 2 opciones](capturas/04_problema2_opciones_y_salida.png)

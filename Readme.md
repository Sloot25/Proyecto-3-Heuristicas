# Proyecto 3 Heuristicas

El presente trabajo es una implementación del algoritmo de optimización basado en reencarnación (RA) para aproximar soluciones al problema Minimum Ones 3SAT, el cual busca minimizar las literales positivas de un problema 3SAT.

## Intancia del Problema

Las intancias del problema se encuentran en la raíz, donde la diseñada bajo mi algoritmo de diseño de formulas 3SAT es "prueba.txt". Mientras que el resto con terminación "cnf" se han tomado de una base de problemas 3SAT.

## Dependencias

Las dependencias utilizadas pueden encontrarse en Cargo.toml, pero es la siguiente:

* rand

## Documento del Proyecto

El documento del proyecto se encuentra dentro de la carpeta Documento, el cual es un LaTex y se encuentra compilado en primera instancia a un pdf.

## Ejecución

El proyecto se ejecuta con

``` 
    cargo run --bin Proyecto3 -r -- <Archivo 3SAT> <Semilla>
```

para una sola ejecución, pero también podemos tener 

``` 
    cargo run --bin concurrent_execution -r -- <Archivo 3SAT> <Semilla Inicial> <Semilla Final>
```


use std::io; //Librería para obtener la entrada del usuario

use rand::prelude::*; // prelude: contiene las partes más utilizadas de rand

fn main() {
    println!("Adivina el número");

    // Generar un número aleatorio entre 1 y 100
    /*
     *  rand::rng, función que nos da el generador de números aleatorios
     *  random_range, metódo en el generador de números aleatorios 
     */
    let numero_secreto = rand::rng().random_range(1..=100);

    println!("El número secreto es: {numero_secreto}");

    println!("Por favor ingresa tu respuesta");


    /*
     * Variable inmutable: let manzanas = 5;
     * Variable mutable:   let mut bananas = 5;
     */
    let mut adivinanza = String::new();

    io::stdin()
        .read_line(&mut adivinanza)
        .expect("Falló al leer la línea"); // Manejo de posibles fallas

    println!("Tu respuesta: {adivinanza}");
}

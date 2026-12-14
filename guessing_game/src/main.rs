use std::io; //Librería para obtener la entrada del usuario

fn main() {
    println!("Adivina el número");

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

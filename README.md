# Laboratorio 2: Conway's Game of Life

Implementacion de Conway's Game of Life en Rust usando Raylib y un framebuffer propio reutilizado del laboratorio anterior. La simulacion se dibuja celda por celda mediante `Framebuffer::point`.

## Conway's Game of Life

El Juego de la Vida es un automata celular en el que cada celula puede estar viva o muerta. En cada generacion se revisan sus ocho vecinos y se aplican cuatro reglas:

- una celula viva con menos de dos vecinos vivos muere por soledad;
- una celula viva con dos o tres vecinos vivos sobrevive;
- una celula viva con mas de tres vecinos vivos muere por sobrepoblacion;
- una celula muerta con exactamente tres vecinos vivos nace.

## Implementacion

La ventana mide `800x800` pixeles y muestra un framebuffer de `100x100` celdas escalado al tamano de la ventana. Cada pixel del framebuffer representa exactamente una celula.

El estado visual se consulta con `Framebuffer::get_color`, usando:

- celula viva: rojo/granate `Color::new(170, 0, 40, 255)`;
- celula muerta: azul oscuro `Color::new(20, 40, 120, 255)`.

La paleta esta inspirada en los colores del FC Barcelona. El fondo completo del framebuffer representa celulas muertas, por eso se ve azul.

La siguiente generacion se calcula en un `Vec<(usize, usize)>` auxiliar y solo despues se reemplaza la generacion actual, evitando modificar el framebuffer mientras se cuentan vecinos. Las posiciones fuera de los limites se ignoran. Cada generacion avanza cada `250 ms` para que la evolucion de las formas sea mas facil de observar.

## Patrones Iniciales

La composicion inicial incluye el escudo del FC Barcelona en el centro y organismos clasicos distribuidos alrededor:

- Block
- Beehive
- Loaf
- Boat
- Tub
- Blinker
- Toad
- Beacon
- Pulsar
- Pentadecathlon
- Glider
- Lightweight spaceship
- Middleweight spaceship
- Flower

Las formas iniciales estan separadas en `src/patterns/`, con un archivo por patron y un `mod.rs` que arma la composicion. Tambien se agregaron organismos extra para aprovechar espacios vacios del framebuffer. El escudo se obtuvo del segundo frame de `image.c`, exportado desde Piskel como una cuadricula de `32x32`. En el codigo Rust se guardo como `BARCA_SHIELD: [&str; 32]`, usando `#` para celulas vivas y `.` para celulas muertas. Los colores originales del archivo C solo se usaron para interpretar el estado inicial, no para pintar el juego.

## Ejecucion

```bash
cargo run
```

Tambien puede ejecutarse en modo optimizado:

```bash
cargo run --release
```

## Evidencia

![Funcionamiento del laboratorio](docs/conways-game-of-life.gif)

La evidencia se encuentra en `docs/conways-game-of-life.gif`.

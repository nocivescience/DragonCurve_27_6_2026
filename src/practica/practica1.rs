use macroquad::prelude::*;

#[macroquad::main("Ventana de despliegue")]

async fn main() {
    draw_text("hola mundo", 20.0, 20.0, 20.0, WHITE);
    next_frame().await  
}

fn calcular_siguiente_punto(x: f32, y: f32, angulo_grados: f32, longitud: f32) -> (f32, f32) {
    let angulo_radianes  = angulo_grados.to_radians();
    let nuevo_x = x +longitud * angulo_radianes;
    let nuevo_y = y +longitud * angulo_radianes;
    (nuevo_x, nuevo_y)
}
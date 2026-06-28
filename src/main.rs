use macroquad::prelude::*;

// Genera la secuencia de giros para la curva de dragón de un orden específico.
// 'true' representa un giro a la derecha, 'false' a la izquierda.
fn generar_dragon(iteraciones: u32) -> Vec<bool> {
    // CORRECCIÓN: Añadida la anotación de tipo explícita para evitar el error de Vec<_>
    let mut pasos: Vec<bool> = Vec::new();
    
    for _ in 0..iteraciones {
        let mut siguiente = pasos.clone();
        siguiente.reverse();
        // Invierte los giros en la copia reflejada
        for giro in siguiente.iter_mut() {
            *giro = !*giro;
        }
        
        pasos.push(true); // Giro central (derecha)
        pasos.extend(siguiente);
    }
    
    pasos
}

#[macroquad::main("Curva del Dragón en Rust")]
async fn main() {
    // Configuraciones de la curva
    let iteraciones = 14; // ¡Cuidado con subirlo mucho! Crece exponencialmente (2^n)
    let longitud_paso = 3.0;
    let giros = generar_dragon(iteraciones);

    loop {
        clear_background(BLACK);

        // Posición inicial (centrada un poco a la derecha/abajo para que quepa bien)
        let mut x = screen_width() * 0.35;
        let mut y = screen_height() * 0.45;
        
        // Dirección inicial: 0 = Derecha, 1 = Abajo, 2 = Izquierda, 3 = Arriba
        let mut direccion = 0; 

        // Dibujar el primer segmento
        let (mut nuevo_x, mut nuevo_y) = avanzar(x, y, direccion, longitud_paso);
        draw_line(x, y, nuevo_x, nuevo_y, 1.5, VIOLET);
        x = nuevo_x;
        y = nuevo_y;

        // Dibujar el resto de la curva basados en la secuencia de giros
        for &giro_derecha in &giros {
            if giro_derecha {
                direccion = (direccion + 1) % 4; // Girar 90° a la derecha
            } else {
                direccion = (direccion + 3) % 4; // Girar 90° a la izquierda (equivalente a -1)
            }

            (nuevo_x, nuevo_y) = avanzar(x, y, direccion, longitud_paso);
            
            // Un degradado simple basado en la posición de la pantalla para que se vea genial
            let color = Color::from_rgba(
                (x / screen_width() * 255.0) as u8,
                150,
                (y / screen_height() * 255.0) as u8,
                255,
            );

            draw_line(x, y, nuevo_x, nuevo_y, 1.2, color);
            x = nuevo_x;
            y = nuevo_y;
        }

        // Mostrar contador en pantalla
        draw_text(&format!("Iteraciones: {}", iteraciones), 20.0, 30.0, 20.0, WHITE);
        draw_text("Presiona ESC para salir", 20.0, 50.0, 16.0, GRAY);

        next_frame().await
    }
}

// Función auxiliar para calcular el siguiente punto
fn avanzar(x: f32, y: f32, direccion: i32, longitud: f32) -> (f32, f32) {
    match direccion {
        0 => (x + longitud, y), // Derecha
        1 => (x, y + longitud), // Abajo
        2 => (x - longitud, y), // Izquierda
        3 => (x, y - longitud), // Arriba
        _ => (x, y),
    }
}
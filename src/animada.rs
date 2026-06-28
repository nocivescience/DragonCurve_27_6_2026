use macroquad::prelude::*;

// Genera la secuencia de giros para la curva de dragón de un orden específico.
// 'true' representa un giro a la derecha, 'false' a la izquierda.
fn generar_dragon(iteraciones: u32) -> Vec<bool> {
    let mut pasos: Vec<bool> = Vec::new();
    
    for _ in 0..iteraciones {
        let mut siguiente = pasos.clone();
        siguiente.reverse();
        for giro in siguiente.iter_mut() {
            *giro = !*giro;
        }
        
        pasos.push(true); // Giro central (derecha)
        pasos.extend(siguiente);
    }
    
    pasos
}

#[macroquad::main("Animación: Curva del Dragón en Rust")]
async fn main() {
    let iteraciones = 14; 
    let longitud_paso = 3.0;
    let giros = generar_dragon(iteraciones);
    let total_segmetos = giros.len();

    // Variables para controlar la animación
    let mut segmentos_a_dibujar = 0;
    let segmentos_por_fotograma = 15; // Ajusta esto para cambiar la velocidad de la animación
    let mut tiempo_espera_final = 0.0;

    loop {
        clear_background(BLACK);

        // --- ACTUALIZACIÓN DE LA ANIMACIÓN ---
        if segmentos_a_dibujar < total_segmetos {
            segmentos_a_dibujar += segmentos_por_fotograma;
            if segmentos_a_dibujar > total_segmetos {
                segmentos_a_dibujar = total_segmetos;
            }
        } else {
            // Si ya terminó de dibujarse, esperamos 2 segundos antes de reiniciar
            tiempo_espera_final += get_frame_time();
            if tiempo_espera_final > 2.0 {
                segmentos_a_dibujar = 0;
                tiempo_espera_final = 0.0;
            }
        }

        // --- DIBUJADO DE LA CURVA ---
        // Posición inicial centrada
        let mut x = screen_width() * 0.35;
        let mut y = screen_height() * 0.45;
        let mut direccion = 0; 

        // Primer segmento
        let (mut nuevo_x, mut nuevo_y) = avanzar(x, y, direccion, longitud_paso);
        draw_line(x, y, nuevo_x, nuevo_y, 1.5, VIOLET);
        x = nuevo_x;
        y = nuevo_y;

        // Dibujar solo hasta el límite actual de la animación
        for i in 0..segmentos_a_dibujar {
            let giro_derecha = giros[i];
            if giro_derecha {
                direccion = (direccion + 1) % 4;
            } else {
                direccion = (direccion + 3) % 4;
            }

            (nuevo_x, nuevo_y) = avanzar(x, y, direccion, longitud_paso);
            
            // Degradado dinámico basado en la posición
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

        // --- Interfaz de usuario (UI) ---
        draw_text(&format!("Iteraciones: {}", iteraciones), 20.0, 30.0, 20.0, WHITE);
        
        let progreso = (segmentos_a_dibujar as f32 / total_segmetos as f32) * 100.0;
        draw_text(&format!("Progreso: {:.1}%", progreso), 20.0, 50.0, 18.0, GREEN);
        
        draw_text("Presiona ESC para salir", 20.0, screen_height() - 20.0, 16.0, GRAY);

        next_frame().await
    }
}

fn avanzar(x: f32, y: f32, direccion: i32, longitud: f32) -> (f32, f32) {
    match direccion {
        0 => (x + longitud, y), 
        1 => (x, y + longitud), 
        2 => (x - longitud, y), 
        3 => (x, y - longitud), 
        _ => (x, y),
    }
}
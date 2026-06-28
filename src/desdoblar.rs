use macroquad::prelude::*;

// Esta estructura representa un punto en la curva con su ángulo
// para calcular la posición fácilmente.
#[derive(Clone, Copy)]
struct Segmento {
    angulo: f32, // En grados (0, 90, 180, 270)
}

#[macroquad::main("Animación: Generación Recursiva del Dragón")]
async fn main() {
    let longitud_segmento = 6.0;
    
    // Empezamos con una sola línea vertical (Orden 0)
    // Usamos ángulos simples: 0 (derecha), 90 (abajo), 180 (izquierda), 270 (arriba)
    let mut angulos: Vec<f32> = vec![0.0];
    let mut iteracion_actual = 0;
    
    // Variables para la animación de rotación
    let mut animando = false;
    let mut angulo_rotacion_actual = 0.0;
    let velocidad_rotacion = 180.0; // grados por segundo

    loop {
        clear_background(BLACK);

        // --- ENTRADA DE USUARIO ---
        if is_key_pressed(KeyCode::Space) && !animando {
            // Iniciar animación para la siguiente iteración
            animando = true;
            angulo_rotacion_actual = 0.0;
        }

        if is_key_pressed(KeyCode::R) {
            // Reiniciar
            angulos = vec![0.0];
            iteracion_actual = 0;
            animando = false;
        }

        // --- ACTUALIZACIÓN DE ANIMACIÓN (RECURSIÓN) ---
        let delta_time = get_frame_time();

        if animando {
            angulo_rotacion_actual += velocidad_rotacion * delta_time;

            if angulo_rotacion_actual >= 90.0 {
                // La animación ha terminado, aplicamos la recursión real:
                
                // 1. Tomar la curva actual (N)
                let actual = angulos.clone();
                
                // 2. Crear una copia y revertirla (para que se conecte por el extremo)
                let mut copia = actual.clone();
                copia.reverse();
                
                // 3. Rotar cada segmento de la copia revertida +90 grados y añadirlo
                for ang in copia {
                    // El giro de la copia sobre sí misma es 90 grados a la derecha.
                    // Para que se conecte, sumamos 90 grados a la dirección original.
                    angulos.push((ang + 90.0) % 360.0);
                }

                iteracion_actual += 1;
                animando = false;
                angulo_rotacion_actual = 0.0;
            }
        }

        // --- DIBUJADO DE LA CURVA ---
        
        // Calculamos un centro aproximado dinámico para que no se salga
        // Esto es un truco simple, el fractal crece mucho.
        let offset_x = screen_width() * (0.35 + (iteracion_actual as f32 * 0.01));
        let offset_y = screen_height() * (0.45 + (iteracion_actual as f32 * 0.01));
        
        let mut x_actual = offset_x;
        let mut y_actual = offset_y;

        // Color base (VIOLETA para la original)
        let color_original = VIOLET;
        let color_copia = RED;

        // 1. Dibujar la curva "base" (la que existía en la iteración anterior)
        // O la primera mitad si estamos animando.
        let num_segmentos_originales = if animando {
            angulos.len() 
        } else if iteracion_actual == 0 {
            1
        } else {
            angulos.len() / 2
        };

        // Guardar la posición del último punto de la base para que sirva de pivote
        let mut x_pivote = x_actual;
        let mut y_pivote = y_actual;

        // Dibujar base (Orden N-1)
        for i in 0..num_segmentos_originales {
            let ang = angulos[i];
            let (nuevo_x, nuevo_y) = calcular_siguiente_punto(x_actual, y_actual, ang, longitud_segmento);
            
            draw_line(x_actual, y_actual, nuevo_x, nuevo_y, 2.0, color_original);
            
            x_actual = nuevo_x;
            y_actual = nuevo_y;
        }
        
        x_pivote = x_actual;
        y_pivote = y_actual;

        // 2. Si estamos animando, dibujar la "copia" girando sobre el pivote
        if animando {
            let mut x_copia_base = x_pivote;
            let mut y_copia_base = y_pivote;

            // La copia es idéntica a la base, pero invertida y girando.
            let mut copia_angulos = angulos.clone();
            copia_angulos.reverse();

            for ang in copia_angulos {
                // El ángulo es: (Ángulo original + giro de 90° + el ángulo de la animación actual)
                // Usamos 90.0 porque la animación va de 0 a 90.
                let angulo_animado = (ang + 90.0 + angulo_rotacion_actual) % 360.0;
                
                let (nuevo_x, nuevo_y) = calcular_siguiente_punto(
                    x_copia_base, 
                    y_copia_base, 
                    angulo_animado, 
                    longitud_segmento
                );
                
                // Color turquesa para la copia que se mueve
                draw_line(x_copia_base, y_copia_base, nuevo_x, nuevo_y, 2.0, color_copia);
                
                x_copia_base = nuevo_x;
                y_copia_base = nuevo_y;
            }
        } 
        // 3. Si NO estamos animando y ya hemos crecido, dibujar la segunda mitad fija (Orden N)
        else if iteracion_actual > 0 {
            for i in num_segmentos_originales..angulos.len() {
                let ang = angulos[i];
                let (nuevo_x, nuevo_y) = calcular_siguiente_punto(x_actual, y_actual, ang, longitud_segmento);
                
                // Una vez fusionadas, usamos el color original pero un poco más oscuro
                draw_line(x_actual, y_actual, nuevo_x, nuevo_y, 2.0, color_original);
                
                x_actual = nuevo_x;
                y_actual = nuevo_y;
            }
        }

        // --- INTERFAZ (UI) ---
        draw_text("GENERACIÓN RECURSIVA", 20.0, 30.0, 25.0, WHITE);
        draw_text(&format!("Orden (Iteración): {}", iteracion_actual), 20.0, 60.0, 20.0, GREEN);
        
        if animando {
             draw_text("Desplegando...", 20.0, 85.0, 20.0, color_copia);
        } else {
             draw_text("Presiona ESPACIO para siguiente Orden", 20.0, 85.0, 20.0, GRAY);
        }
        
        draw_text("R: Reiniciar", 20.0, 110.0, 18.0, GRAY);
        draw_text("ESC: Salir", screen_width() - 80.0, 20.0, 16.0, RED);

        next_frame().await
    }
}

// Función auxiliar para calcular la siguiente posición basada en el ángulo
fn calcular_siguiente_punto(x: f32, y: f32, angulo_grados: f32, longitud: f32) -> (f32, f32) {
    // Usamos trigonometría para permitir ángulos arbitrarios durante la animación
    let angulo_radianes = angulo_grados.to_radians();
    let nuevo_x = x + longitud * angulo_radianes.cos();
    let nuevo_y = y + longitud * angulo_radianes.sin();
    (nuevo_x, nuevo_y)
}
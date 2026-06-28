use macroquad::prelude::*;

// #[derive(Clone, Copy)]
// struct Segmento {
//     angulo: f32,
//     cambio: String,
// }

#[macroquad::main("Animación: Despliegue Interior del Dragón")]
async fn main() {
    let longitud_segmento = 6.0;
    
    // Empezamos con una sola línea horizontal (Orden 0)
    let mut angulos: Vec<f32> = vec![0.0];
    let mut iteracion_actual = 0;

    let mut conteo = 0;
    
    // Variables para la animación de rotación
    let mut animando = false;
    let mut angulo_rotacion_actual = 0.0;
    let velocidad_rotacion = 130.0; // Grados por segundo (un poco más lento para apreciarlo)

    loop {
        clear_background(BLACK);
if is_key_pressed(KeyCode::Y) {
            println!("esto me da indigestión");
        }
        // --- ENTRADA DE USUARIO ---
        if is_key_pressed(KeyCode::Space) && !animando {
            animando = true;
            angulo_rotacion_actual = 0.0;
        }
        
        if is_key_pressed(KeyCode::R) {
            angulos = vec![0.0];
            println!("{:?}", angulos);
            iteracion_actual = 0;
            animando = false;
        }
        if is_key_pressed(KeyCode::T){
            println!("presionando");
        }
        
        if is_key_pressed(KeyCode::Y) {
            conteo +=1;
            if (conteo+1)%3==0 {
                println!("ganaste")
            }else{
                println!("esto me da indigestión");
            }
        }

        // --- ACTUALIZACIÓN DE ANIMACIÓN (RECURSIÓN) ---
        let delta_time = get_frame_time();

        if animando {
            angulo_rotacion_actual += velocidad_rotacion * delta_time;

            if angulo_rotacion_actual >= 90.0 {
                // La animación termina exactamente en 90 grados
                let actual = angulos.clone();
                let mut copia = actual.clone();
                copia.reverse();
                
                for ang in copia {
                    // Al consolidar el paso, fijamos el giro final a +90 grados
                    angulos.push((ang + 90.0) % 360.0);
                }

                iteracion_actual += 1;
                animando = false;
                angulo_rotacion_actual = 0.0;
            }
        }

        // --- DIBUJADO DE LA CURVA ---
        let offset_x = screen_width() * (0.35 + (iteracion_actual as f32 * 0.008));
        let offset_y = screen_height() * (0.45 + (iteracion_actual as f32 * 0.008));
        
        let mut x_actual = offset_x;
        let mut y_actual = offset_y;

        let color_original = VIOLET;
        let color_copia = RED;

        // Determinar cuántos segmentos pertenecen al "padre"
        let num_segmentos_originales = if animando {
            angulos.len() 
        } else if iteracion_actual == 0 {
            1
        } else {
            angulos.len() / 2
        };

        // 1. Dibujar el camino Padre
        for i in 0..num_segmentos_originales {
            let ang = angulos[i];
            let (nuevo_x, nuevo_y) = calcular_siguiente_punto(x_actual, y_actual, ang, longitud_segmento);
            draw_line(x_actual, y_actual, nuevo_x, nuevo_y, 2.0, color_original);
            x_actual = nuevo_x;
            y_actual = nuevo_y;
        }
        
        // El final del padre es nuestro pivote de rotación
        let x_pivote = x_actual;
        let mut y_pivote = y_actual;

        // 2. Si estamos animando, la copia nace del pivote y rota hacia afuera
        if animando {
            let mut x_copia_base = x_pivote;
            let mut y_copia_base = y_pivote;

            let mut copia_angulos = angulos.clone();
            copia_angulos.reverse();

            for ang in copia_angulos {
                // CORRECCIÓN CLAVE: Empezamos en 'ang + 0.0' (copia exacta sobre el padre)
                // y transiciona sumando el ángulo de animación hasta llegar a 'ang + 90.0'
                let angulo_animado = (ang + angulo_rotacion_actual) % 360.0;
                
                let (nuevo_x, nuevo_y) = calcular_siguiente_punto(
                    x_copia_base, 
                    y_copia_base, 
                    angulo_animado, 
                    longitud_segmento
                );
                
                draw_line(x_copia_base, y_copia_base, nuevo_x, nuevo_y, 2.0, color_copia);
                x_copia_base = nuevo_x;
                y_copia_base = nuevo_y;
            }
        } 
        // 3. Si no hay animación activa, dibujar la otra mitad ya fijada
        else if iteracion_actual > 0 {
            for i in num_segmentos_originales..angulos.len() {
                let ang = angulos[i];
                let (nuevo_x, nuevo_y) = calcular_siguiente_punto(x_actual, y_actual, ang, longitud_segmento);
                draw_line(x_actual, y_actual, nuevo_x, nuevo_y, 2.0, color_original);
                x_actual = nuevo_x;
                y_actual = nuevo_y;
            }
        }

        // --- INTERFAZ (UI) ---
        draw_text("GENERACIÓN RECURSIVA (DESDE EL PADRE)", 20.0, 30.0, 25.0, WHITE);
        draw_text(&format!("Orden (Iteración): {}", iteracion_actual), 20.0, 60.0, 20.0, GREEN);
        draw_text(&format!("conteo: {}", conteo), 20.0, 50.0, 20.0, RED);
        
        if animando {
             draw_text(&format!("Abriendo copia: {:.1}° / 90.0°", angulo_rotacion_actual), 20.0, 85.0, 20.0, color_copia);
        } else {
             draw_text("Presiona ESPACIO para desdoblar siguiente orden", 20.0, 85.0, 20.0, GRAY);
        }
        
        draw_text("R: Reiniciar", 20.0, 110.0, 18.0, GRAY);

        next_frame().await
    }
}

fn calcular_siguiente_punto(x: f32, y: f32, angulo_grados: f32, longitud: f32) -> (f32, f32) {
    let angulo_radianes = angulo_grados.to_radians();
    let nuevo_x = x + longitud * angulo_radianes.cos();
    let nuevo_y = y + longitud * angulo_radianes.sin();
    (nuevo_x, nuevo_y)
}
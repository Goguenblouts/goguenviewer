use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct InputEvent {
    pub kind: String,
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub button: Option<String>,
    pub dy: Option<i32>,
    pub key: Option<String>,
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[tauri::command]
fn capture_screen_frame() -> Result<(String, u32, u32), String> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    use image::codecs::jpeg::JpegEncoder;
    use image::imageops::FilterType;
    use image::DynamicImage;
    use std::io::Cursor;
    use xcap::Monitor;

    let monitors = Monitor::all().map_err(|e| e.to_string())?;
    let monitor = monitors
        .into_iter()
        .find(|m| m.is_primary())
        .or_else(|| Monitor::all().ok().and_then(|v| v.into_iter().next()))
        .ok_or("Nenhum monitor encontrado")?;

    let raw = monitor.capture_image().map_err(|e| e.to_string())?;
    let orig_w = raw.width();
    let orig_h = raw.height();

    // Redimensiona para manter fluidez alta no WebSocket (largura máx 1280px)
    let img = if orig_w > 1280 {
        let new_h = (orig_h as f32 * (1280.0 / orig_w as f32)) as u32;
        DynamicImage::ImageRgba8(raw).resize(1280, new_h, FilterType::Nearest)
    } else {
        DynamicImage::ImageRgba8(raw)
    };

    let rgb = img.to_rgb8();
    let mut buf = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut buf, 60);
    encoder
        .encode(rgb.as_raw(), rgb.width(), rgb.height(), image::ExtendedColorType::Rgb8)
        .map_err(|e| e.to_string())?;

    Ok((STANDARD.encode(&buf), orig_w, orig_h))
}

#[cfg(any(target_os = "android", target_os = "ios"))]
#[tauri::command]
fn capture_screen_frame() -> Result<(String, u32, u32), String> {
    Err("Captura de tela nativa disponível apenas no Windows/Desktop".to_string())
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[tauri::command]
fn inject_input(event: InputEvent) -> Result<(), String> {
    use enigo::{Axis, Button, Coordinate, Direction, Enigo, Key, Keyboard, Mouse, Settings};

    let mut enigo = Enigo::new(&Settings::default()).map_err(|e| e.to_string())?;

    match event.kind.as_str() {
        "move" => {
            if let (Some(x), Some(y)) = (event.x, event.y) {
                let _ = enigo.move_mouse(x, y, Coordinate::Abs);
            }
        }
        "click" => {
            let btn = match event.button.as_deref() {
                Some("right") => Button::Right,
                Some("middle") => Button::Middle,
                _ => Button::Left,
            };
            let _ = enigo.button(btn, Direction::Click);
        }
        "dblclick" => {
            let _ = enigo.button(Button::Left, Direction::Click);
            let _ = enigo.button(Button::Left, Direction::Click);
        }
        "scroll" => {
            if let Some(dy) = event.dy {
                let _ = enigo.scroll(dy, Axis::Vertical);
            }
        }
        "key" => {
            if let Some(k) = event.key.as_deref() {
                let mapped = match k {
                    "Enter" => Some(Key::Return),
                    "Backspace" => Some(Key::Backspace),
                    "Tab" => Some(Key::Tab),
                    "Escape" => Some(Key::Escape),
                    " " => Some(Key::Space),
                    "ArrowUp" => Some(Key::UpArrow),
                    "ArrowDown" => Some(Key::DownArrow),
                    "ArrowLeft" => Some(Key::LeftArrow),
                    "ArrowRight" => Some(Key::RightArrow),
                    "Delete" => Some(Key::Delete),
                    "Home" => Some(Key::Home),
                    "End" => Some(Key::End),
                    _ => None,
                };
                if let Some(key) = mapped {
                    let _ = enigo.key(key, Direction::Click);
                } else if k.chars().count() == 1 {
                    let _ = enigo.text(k);
                }
            }
        }
        _ => {}
    }

    Ok(())
}

#[cfg(any(target_os = "android", target_os = "ios"))]
#[tauri::command]
fn inject_input(_event: InputEvent) -> Result<(), String> {
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![capture_screen_frame, inject_input])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar GOGUENVIEWER");
}

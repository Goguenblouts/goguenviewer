use serde::{Deserialize, Serialize};

#[derive(Deserialize, Debug)]
pub struct InputEvent {
    pub kind: String,
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub button: Option<String>,
    pub dy: Option<i32>,
    pub key: Option<String>,
}

#[derive(Serialize, Debug)]
pub struct MonitorInfo {
    pub index: usize,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub is_primary: bool,
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[tauri::command]
fn list_monitors() -> Result<Vec<MonitorInfo>, String> {
    use xcap::Monitor;
    let monitors = Monitor::all().map_err(|e| e.to_string())?;
    Ok(monitors
        .into_iter()
        .enumerate()
        .map(|(i, m)| MonitorInfo {
            index: i,
            name: m.name().to_string(),
            width: m.width(),
            height: m.height(),
            is_primary: m.is_primary(),
        })
        .collect())
}

#[cfg(any(target_os = "android", target_os = "ios"))]
#[tauri::command]
fn list_monitors() -> Result<Vec<MonitorInfo>, String> {
    Ok(vec![])
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[tauri::command]
fn capture_screen_frame(
    monitor_index: Option<usize>,
    quality: Option<u8>,
    max_width: Option<u32>,
) -> Result<(String, u32, u32), String> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    use image::codecs::jpeg::JpegEncoder;
    use image::imageops::FilterType;
    use image::DynamicImage;
    use xcap::Monitor;

    let monitors = Monitor::all().map_err(|e| e.to_string())?;
    if monitors.is_empty() {
        return Err("Nenhum monitor encontrado".to_string());
    }

    let monitor = if let Some(idx) = monitor_index {
        monitors.into_iter().nth(idx).ok_or("Monitor inválido")?
    } else {
        monitors
            .into_iter()
            .find(|m| m.is_primary())
            .or_else(|| Monitor::all().ok().and_then(|v| v.into_iter().next()))
            .ok_or("Nenhum monitor encontrado")?
    };

    let raw = monitor.capture_image().map_err(|e| e.to_string())?;
    let orig_w = raw.width();
    let orig_h = raw.height();

    let target_w = max_width.unwrap_or(1600).max(640);
    let img = if orig_w > target_w {
        let new_h = (orig_h as f32 * (target_w as f32 / orig_w as f32)) as u32;
        DynamicImage::ImageRgba8(raw).resize(target_w, new_h, FilterType::Nearest)
    } else {
        DynamicImage::ImageRgba8(raw)
    };

    let rgb = img.to_rgb8();
    let mut buf = Vec::new();
    let q = quality.unwrap_or(80).clamp(30, 95);
    let mut encoder = JpegEncoder::new_with_quality(&mut buf, q);
    encoder
        .encode(rgb.as_raw(), rgb.width(), rgb.height(), image::ExtendedColorType::Rgb8)
        .map_err(|e| e.to_string())?;

    Ok((STANDARD.encode(&buf), orig_w, orig_h))
}

#[cfg(any(target_os = "android", target_os = "ios"))]
#[tauri::command]
fn capture_screen_frame(
    _monitor_index: Option<usize>,
    _quality: Option<u8>,
    _max_width: Option<u32>,
) -> Result<(String, u32, u32), String> {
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
        .invoke_handler(tauri::generate_handler![
            list_monitors,
            capture_screen_frame,
            inject_input
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar GOGUENVIEWER");
}

#[cfg(not(target_os = "android"))]
use enigo::{Button, Coordinate, Direction, Enigo, Keyboard, Mouse, Settings};
use serde::Deserialize;

#[derive(Deserialize)]
struct InputEvent {
    kind: String,
    x: Option<i32>,
    y: Option<i32>,
    button: Option<String>,
    delta_y: Option<i32>,
    text: Option<String>,
}

#[tauri::command]
fn inject_input(event: InputEvent) -> Result<(), String> {
    #[cfg(not(target_os = "android"))]
    {
        let mut enigo = Enigo::new(&Settings::default()).map_err(|e| e.to_string())?;
        match event.kind.as_str() {
            "move" => {
                if let (Some(x), Some(y)) = (event.x, event.y) {
                    enigo.move_mouse(x, y, Coordinate::Abs).map_err(|e| e.to_string())?;
                }
            }
            "click" => {
                let btn = match event.button.as_deref() {
                    Some("right") => Button::Right,
                    Some("middle") => Button::Middle,
                    _ => Button::Left,
                };
                enigo.button(btn, Direction::Click).map_err(|e| e.to_string())?;
            }
            "scroll" => {
                if let Some(dy) = event.delta_y {
                    enigo.scroll(dy, enigo::Axis::Vertical).map_err(|e| e.to_string())?;
                }
            }
            "key" => {
                if let Some(text) = event.text {
                    enigo.text(&text).map_err(|e| e.to_string())?;
                }
            }
            _ => return Err("Tipo de evento desconhecido".into()),
        }
    }
    #[cfg(target_os = "android")]
    let _ = event;

    Ok(())
}

#[tauri::command]
fn get_device_id() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().subsec_nanos();
    format!("GV-{}-{}", (nanos % 900) + 100, ((nanos / 1000) % 900) + 100)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![inject_input, get_device_id])
        .run(tauri::generate_context!())
        .expect("Erro ao iniciar o GOGUENVIEWER");
}

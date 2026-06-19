use std::sync::Mutex;
use tauri::menu::{Menu, MenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::Manager;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
struct Note {
    id: u32,
    title: String,
    content: String,
}

struct AppState {
    notes: Vec<Note>,
    next_id: u32,
}

fn validate_note(title: &str) -> Result<(), String> {
    if title.is_empty() {
        return Err("제목을 입력하세요.".to_string());
    }
    if title.len() > 200 {
        return Err("제목은 200자 이하로 입력하세요.".to_string());
    }
    Ok(())
}

#[tauri::command]
fn list_notes(state: tauri::State<'_, Mutex<AppState>>) -> Vec<Note> {
    state.lock().unwrap().notes.clone()
}

#[tauri::command]
fn create_note(
    title: String,
    content: String,
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<Note, String> {
    validate_note(&title)?;
    let mut s = state.lock().unwrap();
    let note = Note { id: s.next_id, title, content };
    s.next_id += 1;
    s.notes.push(note.clone());
    Ok(note)
}

#[tauri::command]
fn update_note(
    id: u32,
    title: String,
    content: String,
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<Note, String> {
    validate_note(&title)?;
    let mut s = state.lock().unwrap();
    let note = s.notes.iter_mut().find(|n| n.id == id)
        .ok_or_else(|| format!("{}번 메모를 찾을 수 없습니다.", id))?;
    note.title = title;
    note.content = content;
    Ok(note.clone())
}

#[tauri::command]
fn delete_note(id: u32, state: tauri::State<'_, Mutex<AppState>>) -> Result<(), String> {
    let mut s = state.lock().unwrap();
    let pos = s.notes.iter().position(|n| n.id == id)
        .ok_or_else(|| format!("{}번 메모를 찾을 수 없습니다.", id))?;
    s.notes.remove(pos);
    Ok(())
}

#[tauri::command]
async fn long_task(app: tauri::AppHandle) {
    for i in 0..=100 {
        app.emit("progress", i).unwrap();
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
    }
}

#[tauri::command]
fn open_settings(app: tauri::AppHandle) {
    let _settings_window = tauri::WebviewWindowBuilder::new(
        &app,
        "settings",
        tauri::WebviewUrl::App("settings.html".into()),
    )
    .title("설정")
    .width(500)
    .height(400)
    .resizable(false)
    .build()
    .unwrap();
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_tray::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_shell::init())
        .manage(Mutex::new(AppState { notes: vec![], next_id: 1 }))
        .setup(|app| {
            let new_note = MenuItem::with_id(app, "new_note", "새 메모", true, Some("CmdOrCtrl+N"))?;
            let save = MenuItem::with_id(app, "save", "저장", true, Some("CmdOrCtrl+S"))?;
            let file_menu = Submenu::with_items(app, "파일", true, &[&new_note, &save])?;
            let menu = Menu::with_items(app, &[&file_menu])?;
            app.set_menu(menu)?;

            app.on_menu_event(|app, event| {
                match event.id().as_ref() {
                    "new_note" => println!("새 메모"),
                    "save" => println!("저장"),
                    _ => {}
                }
            });

            let tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                })
                .build(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            open_settings,
            long_task,
            list_notes,
            create_note,
            update_note,
            delete_note,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

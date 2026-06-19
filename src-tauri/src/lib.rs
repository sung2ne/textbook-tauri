use std::sync::Mutex;
use tauri::menu::{Menu, MenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::Manager;
use serde::{Deserialize, Serialize};
use rusqlite::Connection;

#[derive(Serialize, Deserialize, Clone)]
struct Note {
    id: u32,
    title: String,
    content: String,
}

#[derive(Serialize, Deserialize)]
struct Post {
    id: u32,
    title: String,
    body: String,
}

struct DbState(Mutex<Connection>);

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
fn list_notes(state: tauri::State<'_, DbState>) -> Result<Vec<Note>, String> {
    let conn = state.0.lock().unwrap();
    let mut stmt = conn
        .prepare("SELECT id, title, content FROM notes ORDER BY id DESC")
        .map_err(|e| e.to_string())?;
    let notes = stmt
        .query_map([], |row| {
            Ok(Note {
                id: row.get(0)?,
                title: row.get(1)?,
                content: row.get(2)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(notes)
}

#[tauri::command]
fn create_note(
    title: String,
    content: String,
    state: tauri::State<'_, DbState>,
) -> Result<Note, String> {
    validate_note(&title)?;
    let conn = state.0.lock().unwrap();
    conn.execute(
        "INSERT INTO notes (title, content) VALUES (?1, ?2)",
        rusqlite::params![title, content],
    )
    .map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid() as u32;
    Ok(Note { id, title, content })
}

#[tauri::command]
fn update_note(
    id: u32,
    title: String,
    content: String,
    state: tauri::State<'_, DbState>,
) -> Result<Note, String> {
    validate_note(&title)?;
    let conn = state.0.lock().unwrap();
    let affected = conn
        .execute(
            "UPDATE notes SET title = ?1, content = ?2 WHERE id = ?3",
            rusqlite::params![title, content, id],
        )
        .map_err(|e| e.to_string())?;
    if affected == 0 {
        return Err(format!("{}번 메모를 찾을 수 없습니다.", id));
    }
    Ok(Note { id, title, content })
}

#[tauri::command]
fn delete_note(id: u32, state: tauri::State<'_, DbState>) -> Result<(), String> {
    let conn = state.0.lock().unwrap();
    let affected = conn
        .execute("DELETE FROM notes WHERE id = ?1", rusqlite::params![id])
        .map_err(|e| e.to_string())?;
    if affected == 0 {
        return Err(format!("{}번 메모를 찾을 수 없습니다.", id));
    }
    Ok(())
}

#[tauri::command]
async fn fetch_post(id: u32) -> Result<Post, String> {
    let url = format!("https://jsonplaceholder.typicode.com/posts/{}", id);
    let post = reqwest::get(&url)
        .await
        .map_err(|e| e.to_string())?
        .json::<Post>()
        .await
        .map_err(|e| e.to_string())?;
    Ok(post)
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
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir().unwrap();
            std::fs::create_dir_all(&data_dir).unwrap();
            let db_path = data_dir.join("notes.db");
            let conn = Connection::open(db_path).unwrap();
            conn.execute_batch(
                "CREATE TABLE IF NOT EXISTS notes (
                    id      INTEGER PRIMARY KEY AUTOINCREMENT,
                    title   TEXT    NOT NULL,
                    content TEXT    NOT NULL DEFAULT ''
                )",
            )
            .unwrap();
            app.manage(DbState(Mutex::new(conn)));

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
            fetch_post,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

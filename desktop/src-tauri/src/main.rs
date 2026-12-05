#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use qy_movie::server::{run_with, ServerConfig};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::time::Duration;

fn free_port() -> u16 {
    TcpListener::bind(("127.0.0.1", 0))
        .and_then(|l| l.local_addr())
        .map(|a| a.port())
        .unwrap_or(8097)
}

fn data_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("QYMovie")
        .join("tauri")
}

#[tauri::command]
fn quit_app(app: tauri::AppHandle) {
    app.exit(0);
}

fn main() {
    let port = free_port();
    let token = qy_movie::util::md5_hex(&format!("{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)));
    let token = token[..16].to_string();
    let server_token = token.clone();
    let data = data_dir();

    std::thread::spawn(move || {
        if let Err(err) = run_with(ServerConfig {
            host: "127.0.0.1".to_string(),
            port,
            token: server_token,
            data_dir: data,
        }) {
            eprintln!("embedded server error: {err:#}");
        }
    });

    // Wait for the embedded server to accept connections before creating the webview.
    for _ in 0..120 {
        if TcpStream::connect(("127.0.0.1", port)).is_ok() {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![quit_app])
        .setup(move |app| {
            let url = format!("http://127.0.0.1:{}/?token={}", port, token);
            let parsed = url::Url::parse(&url).map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;
            tauri::WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::External(parsed))
                .title("QY for Windows")
                .inner_size(1280.0, 840.0)
                .min_inner_size(1000.0, 640.0)
                .decorations(false)
                .resizable(true)
                .visible(true)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running QY MOVIE Tauri app");
}

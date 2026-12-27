#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use tauri::{WebviewUrl, WebviewWindowBuilder, webview::NewWindowResponse, window::Color};

const CATPLAY: &str = "https://catplay.org/";

fn is_catplay(url: &tauri::Url) -> bool {
    url.scheme() == "https"
        && matches!(url.host_str(), Some("catplay.org" | "www.catplay.org"))
        && url.port_or_known_default() == Some(443)
        && url.username().is_empty()
        && url.password().is_none()
}

fn open_external(url: &tauri::Url) {
    if url.scheme() == "https" && url.username().is_empty() && url.password().is_none() {
        let _ = open::that_detached(url.as_str());
    }
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let home = CATPLAY.parse()?;
            WebviewWindowBuilder::new(app, "catplay", WebviewUrl::External(home))
                .title("Catplay")
                .inner_size(1280.0, 850.0)
                .min_inner_size(720.0, 520.0)
                .background_color(Color(15, 15, 15, 255))
                .center()
                .disable_drag_drop_handler()
                .devtools(false)
                .on_navigation(|url| {
                    if is_catplay(url) {
                        true
                    } else {
                        open_external(url);
                        false
                    }
                })
                .on_new_window(|url, _| {
                    if is_catplay(&url) {
                        NewWindowResponse::Allow
                    } else {
                        open_external(&url);
                        NewWindowResponse::Deny
                    }
                })
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Catplay could not start");
}

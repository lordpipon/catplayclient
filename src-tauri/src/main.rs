#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use tauri::{
    AppHandle, Manager, Url, WebviewUrl, WebviewWindowBuilder, webview::NewWindowResponse,
    window::Color,
};

const CATPLAY: &str = "https://catplay.org/";
const WINDOW: &str = "catplay";

fn is_catplay(url: &Url) -> bool {
    url.scheme() == "https"
        && url.host_str() == Some("catplay.org")
        && url.port_or_known_default() == Some(443)
        && url.username().is_empty()
        && url.password().is_none()
}

fn explain_google_sign_in(app: &AppHandle, url: &Url) {
    if url.host_str() != Some("accounts.google.com") {
        return;
    }
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(window) = handle.get_webview_window(WINDOW) {
            let _ = window.eval(
                "window.alert('Google sign-in requires support from the Catplay server. Use email sign-in in this app.');",
            );
        }
    });
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let home = CATPLAY.parse()?;
            let navigation_app = app.handle().clone();
            let popup_app = app.handle().clone();
            WebviewWindowBuilder::new(app, WINDOW, WebviewUrl::External(home))
                .title("Catplay")
                .inner_size(1280.0, 850.0)
                .min_inner_size(720.0, 520.0)
                .background_color(Color(15, 15, 15, 255))
                .center()
                .disable_drag_drop_handler()
                .devtools(false)
                .on_navigation(move |url| {
                    let allowed = is_catplay(url);
                    if !allowed {
                        explain_google_sign_in(&navigation_app, url);
                    }
                    allowed
                })
                .on_new_window(move |url, _| {
                    if is_catplay(&url) {
                        let handle = popup_app.clone();
                        let _ = popup_app.run_on_main_thread(move || {
                            if let Some(window) = handle.get_webview_window(WINDOW) {
                                let _ = window.navigate(url);
                            }
                        });
                    } else {
                        explain_google_sign_in(&popup_app, &url);
                    }
                    NewWindowResponse::Deny
                })
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Catplay could not start");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restricts_top_level_navigation_to_catplay_https() {
        assert!(is_catplay(
            &Url::parse("https://catplay.org/market").unwrap()
        ));
        assert!(is_catplay(&Url::parse("https://catplay.org:443/").unwrap()));
        for url in [
            "http://catplay.org/",
            "https://catplay.org:8443/",
            "https://www.catplay.org/",
            "https://catplay.org.example/",
            "https://catplay.org@accounts.google.com/",
            "https://guest@catplay.org/",
            "file:///test",
        ] {
            assert!(!is_catplay(&Url::parse(url).unwrap()), "{url}");
        }
    }
}

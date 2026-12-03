use tauri::webview::NewWindowResponse;
use tauri::{App, Runtime, WebviewWindowBuilder};
use url::Url;

#[cfg(all(test, windows))]
mod smoke;

pub(crate) fn create_main_window<R: Runtime>(app: &App<R>) -> tauri::Result<()> {
    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == "main")
        .expect("main window configuration");
    let development = if tauri::is_dev() {
        app.config().build.dev_url.clone()
    } else {
        None
    };
    let scheme = if cfg!(any(windows, target_os = "android")) {
        if config.use_https_scheme { "https" } else { "http" }
    } else {
        "tauri"
    };
    let host = if cfg!(any(windows, target_os = "android")) {
        "tauri.localhost"
    } else {
        "localhost"
    };
    WebviewWindowBuilder::from_config(app, config)?
        .on_navigation(move |url| trusted_navigation(url, scheme, host, development.as_ref()))
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .build()?;
    Ok(())
}

fn trusted_navigation(url: &Url, scheme: &str, host: &str, development: Option<&Url>) -> bool {
    if !url.username().is_empty() || url.password().is_some() {
        return false;
    }
    if let Some(dev_url) = development {
        return matches!(dev_url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"))
            && url.scheme() == dev_url.scheme()
            && url.host() == dev_url.host()
            && url.port_or_known_default() == dev_url.port_or_known_default();
    }
    url.scheme() == scheme && url.host_str() == Some(host) && url.port().is_none()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn production_navigation_is_limited_to_the_configured_app_origin() {
        let allow = |value| trusted_navigation(&Url::parse(value).unwrap(), "http", "tauri.localhost", None);
        assert!(allow("http://tauri.localhost/apps?view=all#main"));
        assert!(!allow("https://tauri.localhost/"));
        assert!(!allow("http://tauri.localhost:1420/"));
        assert!(!allow("https://example.invalid/"));
        assert!(!allow("blob:http://tauri.localhost/fixture"));
        assert!(!allow("http://local@tauri.localhost/"));
    }

    #[test]
    fn dev_navigation_uses_the_exact_loopback_origin() {
        let dev = Url::parse("http://localhost:1420").unwrap();
        let allow = |value| trusted_navigation(&Url::parse(value).unwrap(), "http", "tauri.localhost", Some(&dev));
        assert!(allow("http://localhost:1420/settings"));
        assert!(!allow("http://localhost:1421/settings"));
        assert!(!allow("http://127.0.0.1:1420/settings"));
        assert!(!allow("http://tauri.localhost/settings"));
    }
}

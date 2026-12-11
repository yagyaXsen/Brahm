use crate::{configure, now, Runtime};
use brahm_reminders::Setting;
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, PhysicalPosition, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};

pub fn main_window(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    let builder = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("Brahm")
        .inner_size(1120.0, 760.0)
        .min_inner_size(800.0, 600.0)
        .center();
    #[cfg(target_os = "macos")]
    let builder = builder
        .title_bar_style(tauri::TitleBarStyle::Overlay)
        .hidden_title(true);
    builder.build()
}

pub fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

pub fn panel(app: &AppHandle, focus: bool) -> tauri::Result<()> {
    let window = match app.get_webview_window("overlay") {
        Some(window) => window,
        None => WebviewWindowBuilder::new(app, "overlay", WebviewUrl::App("index.html".into()))
            .title("Brahm Reminder")
            .inner_size(440.0, 320.0)
            .min_inner_size(400.0, 240.0)
            .resizable(true)
            .always_on_top(true)
            .skip_taskbar(true)
            .visible(false)
            .focused(false)
            .build()?,
    };
    if !focus {
        let monitor = app.primary_monitor()?.or(window.current_monitor()?);
        if let Some(monitor) = monitor {
            let work = monitor.work_area();
            let size = window.outer_size()?;
            let gap = (16.0 * monitor.scale_factor()).round() as i32;
            let x = work.position.x + (work.size.width as i32 - size.width as i32 - gap).max(0);
            let y = work.position.y
                + if cfg!(target_os = "macos") {
                    gap
                } else {
                    (work.size.height as i32 - size.height as i32 - gap).max(0)
                };
            let _ = window.set_position(PhysicalPosition::new(x, y));
        }
    }
    window.show()?;
    if focus {
        window.set_focus()?;
    }
    Ok(())
}

pub fn tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Open Brahm", true, None::<&str>)?;
    let new = MenuItem::with_id(app, "new", "New reminder…", true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", "Settings…", true, None::<&str>)?;
    let pause = MenuItem::with_id(app, "pause", "Pause for 1 hour", true, None::<&str>)?;
    let resume = MenuItem::with_id(app, "resume", "Resume reminders", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Brahm", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &new, &settings, &pause, &resume, &quit])?;
    #[cfg(target_os = "macos")]
    let pixels = include_bytes!("../icons/tray-mac.rgba");
    #[cfg(not(target_os = "macos"))]
    let pixels = include_bytes!("../icons/tray-desktop.rgba");
    let icon = tauri::image::Image::new(pixels, 36, 36);
    let builder = TrayIconBuilder::with_id("brahm");
    #[cfg(target_os = "macos")]
    let builder = builder.icon_templated(icon);
    #[cfg(not(target_os = "macos"))]
    let builder = builder.icon(icon);
    builder
        .tooltip("Brahm")
        .menu(&menu)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_main(app),
            key @ ("new" | "settings") => {
                show_main(app);
                let _ = app.emit_to("main", "brahm-navigate", key);
            }
            "pause" => {
                let _ = configure(
                    app.clone(),
                    app.state::<Runtime>(),
                    Setting::Pause(Some(now() + 3600)),
                );
            }
            "resume" => {
                let _ = configure(app.clone(), app.state::<Runtime>(), Setting::Pause(None));
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}

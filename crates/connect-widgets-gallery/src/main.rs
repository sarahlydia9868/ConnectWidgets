#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod icon_data;
mod pages;
mod sample_card;
mod window_chrome;

fn main() {
    #[cfg(feature = "desktop")]
    {
        use connect_widgets::load_window_state;
        use dioxus::desktop::{
            tao::dpi::PhysicalPosition, Config, LogicalSize, WindowBuilder,
        };

        let saved = load_window_state(window_chrome::GALLERY_STORAGE_KEY).unwrap_or_default();
        let icon = icon_data::load_desktop_icon();
        let mut window = WindowBuilder::new()
            .with_title("ConnectWidgets Gallery")
            .with_decorations(false)
            .with_resizable(true)
            .with_maximized(saved.maximized)
            .with_window_icon(icon.clone())
            .with_inner_size(LogicalSize::new(saved.width, saved.height))
            .with_min_inner_size(LogicalSize::new(360.0, 520.0));

        if let (Some(px), Some(py)) = (saved.x, saved.y) {
            window = window.with_position(PhysicalPosition::new(px, py));
        }

        #[cfg(target_os = "windows")]
        {
            use dioxus::desktop::tao::platform::windows::WindowBuilderExtWindows;
            window = window.with_taskbar_icon(icon.clone());
        }

        let mut cfg = Config::new().with_window(window).with_menu(None);
        if let Some(ic) = icon {
            cfg = cfg.with_icon(ic);
        }

        dioxus::LaunchBuilder::desktop()
            .with_cfg(cfg)
            .launch(app::PlaygroundApp);
    }

    #[cfg(not(feature = "desktop"))]
    {
        dioxus::launch(app::PlaygroundApp);
    }
}

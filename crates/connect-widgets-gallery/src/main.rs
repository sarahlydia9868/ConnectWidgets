#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod pages;
mod sample_card;

fn main() {
    #[cfg(feature = "desktop")]
    {
        use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
        let window = WindowBuilder::new()
            .with_title("ConnectWidgets Gallery")
            .with_inner_size(LogicalSize::new(1380.0, 880.0))
            .with_min_inner_size(LogicalSize::new(360.0, 520.0));
        dioxus::LaunchBuilder::desktop()
            .with_cfg(Config::new().with_window(window))
            .launch(app::PlaygroundApp);
    }

    #[cfg(not(feature = "desktop"))]
    {
        dioxus::launch(app::PlaygroundApp);
    }
}

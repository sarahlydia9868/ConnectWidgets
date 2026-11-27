use std::rc::Rc;

use dioxus::prelude::*;

use super::palette::{
    compute_accent_palette, normalize_hex, AccentPalette, ThemeMode, DEFAULT_ACCENT_HEX,
};

const TOKENS_CSS: &str = include_str!("../../assets/tokens.css");
const SURFACES_CSS: &str = include_str!("../../assets/surfaces.css");
const KEYFRAMES_CSS: &str = include_str!("../../assets/keyframes.css");
const LAYOUT_CSS: &str = include_str!("../../assets/layout.css");
const CONTROLS_CSS: &str = include_str!("../../assets/controls.css");
const TIMELINE_CSS: &str = include_str!("../../assets/timeline.css");
const STUDIO_CSS: &str = include_str!("../../assets/studio.css");
const STUDIO_PANELS_CSS: &str = include_str!("../../assets/studio_panels.css");

pub fn embedded_stylesheet() -> String {
    format!(
        "{TOKENS_CSS}\n{SURFACES_CSS}\n{KEYFRAMES_CSS}\n{LAYOUT_CSS}\n{CONTROLS_CSS}\n{TIMELINE_CSS}\n{STUDIO_CSS}\n{STUDIO_PANELS_CSS}"
    )
}

#[derive(Clone, Copy)]
pub struct ConnectThemeContext {
    pub mode: Signal<ThemeMode>,
    pub accent_hex: Signal<String>,
    pub reduced_motion: Signal<bool>,
    pub viewport_el: Signal<Option<Rc<MountedData>>>,
}

impl ConnectThemeContext {
    pub fn palette(&self) -> AccentPalette {
        compute_accent_palette(&self.accent_hex.read())
    }

    pub async fn viewport_size(&self) -> (f64, f64) {
        if let Some(el) = (self.viewport_el)() {
            if let Ok(rect) = el.get_client_rect().await {
                let w = if rect.size.width > 0.0 { rect.size.width } else { 1280.0 };
                let h = if rect.size.height > 0.0 { rect.size.height } else { 840.0 };
                return (w, h);
            }
        }
        (1280.0, 840.0)
    }
}

pub fn use_connect_theme() -> ConnectThemeContext {
    use_context::<ConnectThemeContext>()
}

#[component]
pub fn ConnectThemeProvider(
    #[props(default = ThemeMode::Dark)] default_mode: ThemeMode,
    #[props(default = DEFAULT_ACCENT_HEX.to_string())] default_accent_hex: String,
    #[props(default = false)] reduced_motion: bool,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    let mode = use_signal(|| default_mode);
    let accent_hex = use_signal(|| normalize_hex(&default_accent_hex));
    let reduced = use_signal(|| reduced_motion);
    let mut viewport_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);

    let ctx = ConnectThemeContext {
        mode,
        accent_hex,
        reduced_motion: reduced,
        viewport_el,
    };
    use_context_provider(|| ctx);

    let current_mode = (*mode.read()).as_str();
    let palette = compute_accent_palette(&accent_hex.read());
    let inline_vars = palette.to_inline_css_vars();
    let stylesheet = use_hook(embedded_stylesheet);

    rsx! {
        style { "{stylesheet}" }
        div {
            "data-cw-theme": "",
            "data-cw-mode": "{current_mode}",
            "data-cw-reduced-motion": if *reduced.read() { "true" } else { "false" },
            class: "cw-root {class}",
            style: "{inline_vars}",
            onmounted: move |evt| viewport_el.set(Some(evt.data())),
            {children}
        }
    }
}

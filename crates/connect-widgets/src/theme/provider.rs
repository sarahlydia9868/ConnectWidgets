use std::rc::Rc;

use dioxus::prelude::*;

use super::palette::{
    compute_accent_palette, normalize_hex, AccentPalette, ThemeMode, DEFAULT_ACCENT_HEX,
};
use super::system_accent::{detect_system_accent_hex, parse_css_color_to_hex};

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
    pub auto_accent: Signal<bool>,
    pub system_accent_hex: Signal<Option<String>>,
    pub reduced_motion: Signal<bool>,
    pub viewport_el: Signal<Option<Rc<MountedData>>>,
}

impl ConnectThemeContext {
    pub fn palette(&self) -> AccentPalette {
        compute_accent_palette(&self.accent_hex.read())
    }

    pub fn set_custom_accent(&mut self, hex: impl Into<String>) {
        self.auto_accent.set(false);
        self.accent_hex.set(normalize_hex(&hex.into()));
    }

    pub fn set_auto_accent(&mut self, enabled: bool) {
        self.auto_accent.set(enabled);
        if enabled {
            if let Some(sys_hex) = detect_system_accent_hex() {
                self.system_accent_hex.set(Some(sys_hex.clone()));
                self.accent_hex.set(sys_hex);
            } else if let Some(cached) = (self.system_accent_hex)() {
                self.accent_hex.set(cached);
            }
        }
    }

    pub async fn viewport_size(&self) -> (f64, f64) {
        if let Some(el) = (self.viewport_el)() {
            if let Ok(rect) = el.get_client_rect().await {
                let w = if rect.size.width > 0.0 {
                    rect.size.width
                } else {
                    1280.0
                };
                let h = if rect.size.height > 0.0 {
                    rect.size.height
                } else {
                    840.0
                };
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
    #[props(default = false)] default_auto_accent: bool,
    #[props(default = false)] reduced_motion: bool,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    let initial_sys = use_hook(detect_system_accent_hex);
    let mode = use_signal(|| default_mode);
    let mut system_accent_hex = use_signal(|| initial_sys.clone());
    let auto_accent = use_signal(|| default_auto_accent);
    let mut accent_hex = use_signal(|| {
        if default_auto_accent {
            initial_sys
                .clone()
                .unwrap_or_else(|| normalize_hex(&default_accent_hex))
        } else {
            normalize_hex(&default_accent_hex)
        }
    });
    let reduced = use_signal(|| reduced_motion);
    let mut viewport_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut watcher_gen = use_signal(|| 0_u64);

    let ctx = ConnectThemeContext {
        mode,
        accent_hex,
        auto_accent,
        system_accent_hex,
        reduced_motion: reduced,
        viewport_el,
    };
    use_context_provider(|| ctx);

    use_effect(move || {
        let is_auto = auto_accent();
        let next_gen = *watcher_gen.peek() + 1;
        watcher_gen.set(next_gen);
        if !is_auto {
            return;
        }

        if let Some(native_hex) = detect_system_accent_hex() {
            if *system_accent_hex.peek() != Some(native_hex.clone()) {
                system_accent_hex.set(Some(native_hex.clone()));
            }
            if *accent_hex.peek() != native_hex {
                accent_hex.set(native_hex);
            }
        }

        spawn(async move {
            let mut eval = document::eval(
                r#"
                const readWebViewAccent = () => {
                    const root = document.documentElement;
                    if (root) {
                        const bridged = getComputedStyle(root).getPropertyValue('--cw-native-accent').trim();
                        if (bridged) return 'bridge:' + bridged;
                    }
                    if (!document.body) return '';
                    const probe = document.createElement('span');
                    probe.style.cssText = 'position:fixed;opacity:0;pointer-events:none;background-color:AccentColor;';
                    document.body.appendChild(probe);
                    const raw = getComputedStyle(probe).backgroundColor || '';
                    probe.remove();
                    return 'css:' + raw;
                };
                const emitAccent = () => {
                    try { dioxus.send(readWebViewAccent()); } catch (_) {}
                };
                const onVis = () => {
                    if (document.visibilityState === 'visible') emitAccent();
                };
                window.addEventListener('focus', emitAccent);
                document.addEventListener('visibilitychange', onVis);
                emitAccent();
                dioxus.recv().finally(() => {
                    window.removeEventListener('focus', emitAccent);
                    document.removeEventListener('visibilitychange', onVis);
                });
                "#,
            );

            while let Ok(msg) = eval.recv::<String>().await {
                if *watcher_gen.peek() != next_gen || !*auto_accent.peek() {
                    let _ = eval.send(true);
                    break;
                }
                let bridged_hex = msg
                    .strip_prefix("bridge:")
                    .and_then(parse_css_color_to_hex);
                let css_hex = msg.strip_prefix("css:").and_then(parse_css_color_to_hex);
                let resolved = bridged_hex
                    .or_else(detect_system_accent_hex)
                    .or(css_hex);
                if let Some(hex) = resolved {
                    if *system_accent_hex.peek() != Some(hex.clone()) {
                        system_accent_hex.set(Some(hex.clone()));
                    }
                    if *accent_hex.peek() != hex {
                        accent_hex.set(hex);
                    }
                }
            }
        });
    });

    let current_mode = (*mode.read()).as_str();
    let is_auto_attr = if *auto_accent.read() { "true" } else { "false" };
    let palette = compute_accent_palette(&accent_hex.read());
    let inline_vars = palette.to_inline_css_vars();
    let stylesheet = use_hook(embedded_stylesheet);

    rsx! {
        style { "{stylesheet}" }
        div {
            "data-cw-theme": "",
            "data-cw-mode": "{current_mode}",
            "data-cw-auto-accent": "{is_auto_attr}",
            "data-cw-reduced-motion": if *reduced.read() { "true" } else { "false" },
            class: "cw-root {class}",
            style: "{inline_vars}",
            onmounted: move |evt| viewport_el.set(Some(evt.data())),
            {children}
        }
    }
}

use std::rc::Rc;

use dioxus::prelude::*;

use super::appearance::SurfaceSettings;
use super::backdrop_model::BackdropSettings;
use super::palette::{
    compute_accent_palette, normalize_hex, AccentPalette, ThemeMode, ThemePreference,
    DEFAULT_ACCENT_HEX,
};
use super::persistence::{load_theme_config, save_theme_config, PersistedThemeConfig};
use super::system_accent::{
    detect_system_accent_hex, detect_system_theme_mode, parse_css_color_to_hex,
};

const TOKENS_CSS: &str = include_str!("../../assets/tokens.css");
const SURFACES_CSS: &str = include_str!("../../assets/surfaces.css");
const KEYFRAMES_CSS: &str = include_str!("../../assets/keyframes.css");
const LAYOUT_CSS: &str = include_str!("../../assets/layout.css");
const DOCK_CSS: &str = include_str!("../../assets/dock.css");
const BACKDROP_CSS: &str = include_str!("../../assets/backdrop.css");
const CONTROLS_CSS: &str = include_str!("../../assets/controls.css");
#[cfg(feature = "studio")]
const TIMELINE_CSS: &str = include_str!("../../assets/timeline.css");
#[cfg(feature = "studio")]
const STUDIO_CSS: &str = include_str!("../../assets/studio.css");
const STUDIO_PANELS_CSS: &str = include_str!("../../assets/studio_panels.css");
const COLOR_STUDIO_CSS: &str = include_str!("../../assets/color_studio.css");
#[cfg(feature = "studio")]
const NODE_GRAPH_CSS: &str = include_str!("../../assets/node_graph.css");
const STUDIO_SHELL_CSS: &str = include_str!("../../assets/studio_shell.css");
const DATA_MEDIA_CSS: &str = include_str!("../../assets/data_media.css");
const EXPLORER_MEDIA_CSS: &str = include_str!("../../assets/explorer_media.css");
const HEX_VIEWER_CSS: &str = include_str!("../../assets/hex_viewer.css");
const STUDIO_EXTRA_CSS: &str = include_str!("../../assets/studio_extra.css");
const STUDIO_PRO_CSS: &str = include_str!("../../assets/studio_pro.css");
const STUDIO_WIDGETS_CSS: &str = include_str!("../../assets/studio_widgets.css");

pub fn embedded_stylesheet() -> String {
    let base = format!(
        "{TOKENS_CSS}\n{SURFACES_CSS}\n{KEYFRAMES_CSS}\n{LAYOUT_CSS}\n{DOCK_CSS}\n{BACKDROP_CSS}\n\
         {CONTROLS_CSS}\n{STUDIO_PANELS_CSS}\n{COLOR_STUDIO_CSS}\n{STUDIO_SHELL_CSS}\n\
         {DATA_MEDIA_CSS}\n{EXPLORER_MEDIA_CSS}\n{HEX_VIEWER_CSS}\n{STUDIO_EXTRA_CSS}\n{STUDIO_PRO_CSS}\n{STUDIO_WIDGETS_CSS}"
    );
    #[cfg(feature = "studio")]
    {
        format!("{base}\n{TIMELINE_CSS}\n{STUDIO_CSS}\n{NODE_GRAPH_CSS}")
    }
    #[cfg(not(feature = "studio"))]
    {
        base
    }
}

#[derive(Clone, Copy)]
pub struct ConnectThemeContext {
    pub mode: Signal<ThemeMode>,
    pub mode_preference: Signal<ThemePreference>,
    pub accent_hex: Signal<String>,
    pub auto_accent: Signal<bool>,
    pub system_accent_hex: Signal<Option<String>>,
    pub surface: Signal<SurfaceSettings>,
    pub backdrop: Signal<BackdropSettings>,
    pub reduced_motion: Signal<bool>,
    pub viewport_el: Signal<Option<Rc<MountedData>>>,
}

impl ConnectThemeContext {
    pub fn palette(&self) -> AccentPalette {
        compute_accent_palette(&self.accent_hex.read())
    }

    pub fn set_mode_preference(&mut self, pref: ThemePreference) {
        self.mode_preference.set(pref);
        match pref {
            ThemePreference::Dark => self.mode.set(ThemeMode::Dark),
            ThemePreference::Light => self.mode.set(ThemeMode::Light),
            ThemePreference::Auto => {
                if let Some(sys_m) = detect_system_theme_mode() {
                    self.mode.set(sys_m);
                }
            }
        }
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
    #[props(default = false)] default_auto_mode: bool,
    #[props(default = DEFAULT_ACCENT_HEX.to_string())] default_accent_hex: String,
    #[props(default = false)] default_auto_accent: bool,
    #[props(default = false)] reduced_motion: bool,
    #[props(default)] storage_key: Option<String>,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    let initial_sys_accent = use_hook(detect_system_accent_hex);
    let initial_sys_mode = use_hook(detect_system_theme_mode);
    let persisted = use_hook(|| storage_key.as_deref().and_then(load_theme_config));

    let init_pref = persisted.as_ref().map(|p| p.mode_preference).unwrap_or_else(|| {
        if default_auto_mode {
            ThemePreference::Auto
        } else {
            match default_mode {
                ThemeMode::Dark => ThemePreference::Dark,
                ThemeMode::Light => ThemePreference::Light,
            }
        }
    });
    let init_auto_acc = persisted
        .as_ref()
        .map(|p| p.auto_accent)
        .unwrap_or(default_auto_accent);
    let init_custom_hex = persisted
        .as_ref()
        .map(|p| p.accent_hex.clone())
        .unwrap_or_else(|| normalize_hex(&default_accent_hex));
    let init_reduced = persisted
        .as_ref()
        .map(|p| p.reduced_motion)
        .unwrap_or(reduced_motion);
    let init_surface = persisted
        .as_ref()
        .map(|p| p.surface)
        .unwrap_or_default();
    let init_backdrop = persisted
        .as_ref()
        .map(|p| p.backdrop)
        .unwrap_or_default();

    let mode_preference = use_signal(|| init_pref);
    let mut mode = use_signal(|| match init_pref {
        ThemePreference::Dark => ThemeMode::Dark,
        ThemePreference::Light => ThemeMode::Light,
        ThemePreference::Auto => initial_sys_mode.unwrap_or(default_mode),
    });
    let mut system_accent_hex = use_signal(|| initial_sys_accent.clone());
    let auto_accent = use_signal(|| init_auto_acc);
    let mut accent_hex = use_signal(|| {
        if init_auto_acc {
            initial_sys_accent
                .clone()
                .unwrap_or_else(|| init_custom_hex.clone())
        } else {
            init_custom_hex
        }
    });
    let reduced = use_signal(|| init_reduced);
    let surface = use_signal(|| init_surface);
    let backdrop = use_signal(|| init_backdrop);
    let mut viewport_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut watcher_gen = use_signal(|| 0_u64);
    let mut save_gen = use_signal(|| 0_u64);
    let mut skip_initial_save = use_signal(|| true);
    let persist_slot = use_signal(|| storage_key.clone());

    let ctx = ConnectThemeContext {
        mode,
        mode_preference,
        accent_hex,
        auto_accent,
        system_accent_hex,
        surface,
        backdrop,
        reduced_motion: reduced,
        viewport_el,
    };
    use_context_provider(|| ctx);

    use_effect(move || {
        let _ = document::eval(
            r#"
            if (!window.__cwCardSpotInit) {
                window.__cwCardSpotInit = true;
                let activeCard = null, cx = 0, cy = 0, spotRaf = 0;
                const clearSpot = () => {
                    if (activeCard) {
                        activeCard.removeAttribute('data-spot');
                        activeCard = null;
                    }
                };
                window.addEventListener('pointermove', (e) => {
                    const next = e.target && e.target.closest ? e.target.closest('.cw-card-interactive') : null;
                    if (next !== activeCard) {
                        if (activeCard) activeCard.removeAttribute('data-spot');
                        activeCard = next;
                    }
                    if (!activeCard) return;
                    cx = e.clientX; cy = e.clientY;
                    if (!spotRaf) {
                        spotRaf = requestAnimationFrame(() => {
                            spotRaf = 0;
                            if (!activeCard) return;
                            const r = activeCard.getBoundingClientRect();
                            activeCard.setAttribute('data-spot', 'true');
                            activeCard.style.setProperty('--cw-spot-x', (cx - r.left).toFixed(1) + 'px');
                            activeCard.style.setProperty('--cw-spot-y', (cy - r.top).toFixed(1) + 'px');
                        });
                    }
                }, { passive: true });
                window.addEventListener('pointerleave', clearSpot, { passive: true });
                window.addEventListener('pointerdown', (e) => {
                    if (e.button !== 0) return;
                    const btn = e.target && e.target.closest ? e.target.closest('.cw-btn:not(:disabled), .cw-icon-btn:not(:disabled)') : null;
                    if (!btn) return;
                    const root = btn.closest('[data-cw-reduced-motion]');
                    if (root && root.getAttribute('data-cw-reduced-motion') === 'true') return;
                    const r = btn.getBoundingClientRect();
                    const rip = document.createElement('span');
                    rip.className = 'cw-btn-ripple';
                    rip.style.left = (e.clientX - r.left).toFixed(1) + 'px';
                    rip.style.top = (e.clientY - r.top).toFixed(1) + 'px';
                    btn.appendChild(rip);
                    rip.addEventListener('animationend', () => rip.remove(), { once: true });
                    setTimeout(() => { if (rip.parentNode) rip.remove(); }, 600);
                }, { passive: true });
            }
            "#,
        );
    });

    use_effect(move || {
        let pref = mode_preference();
        let is_auto = auto_accent();
        let hex = accent_hex();
        let red = reduced();
        let surf = surface();
        let bd = backdrop();
        if *skip_initial_save.peek() {
            skip_initial_save.set(false);
            return;
        }
        let Some(key) = persist_slot.read().clone() else {
            return;
        };
        let my_gen = *save_gen.peek() + 1;
        save_gen.set(my_gen);
        let cfg = PersistedThemeConfig {
            mode_preference: pref,
            auto_accent: is_auto,
            accent_hex: hex,
            reduced_motion: red,
            surface: surf,
            backdrop: bd,
        };
        spawn(async move {
            let mut timer = document::eval("setTimeout(() => { try { dioxus.send(true); } catch (_) {} }, 220);");
            let _ = timer.recv::<bool>().await;
            if *save_gen.peek() == my_gen {
                save_theme_config(&key, &cfg);
            }
        });
    });

    use_effect(move || {
        let is_auto_acc = auto_accent();
        let is_auto_m = mode_preference() == ThemePreference::Auto;
        let next_gen = *watcher_gen.peek() + 1;
        watcher_gen.set(next_gen);
        if !is_auto_acc && !is_auto_m {
            return;
        }

        if is_auto_acc {
            if let Some(native_hex) = detect_system_accent_hex() {
                if *system_accent_hex.peek() != Some(native_hex.clone()) {
                    system_accent_hex.set(Some(native_hex.clone()));
                }
                if *accent_hex.peek() != native_hex {
                    accent_hex.set(native_hex);
                }
            }
        }
        if is_auto_m {
            if let Some(sys_m) = detect_system_theme_mode() {
                if *mode.peek() != sys_m {
                    mode.set(sys_m);
                }
            }
        }

        spawn(async move {
            let mut eval = document::eval(
                r#"
                const mql = window.matchMedia ? window.matchMedia('(prefers-color-scheme: dark)') : null;
                const readSystemState = () => {
                    const isDark = mql ? (mql.matches ? '1' : '0') : '';
                    const root = document.documentElement;
                    let acc = '';
                    if (root) {
                        const bridged = getComputedStyle(root).getPropertyValue('--cw-native-accent').trim();
                        if (bridged) acc = 'bridge:' + bridged;
                    }
                    if (!acc && document.body) {
                        const probe = document.createElement('span');
                        probe.style.cssText = 'position:fixed;opacity:0;pointer-events:none;background-color:AccentColor;';
                        document.body.appendChild(probe);
                        acc = 'css:' + (getComputedStyle(probe).backgroundColor || '');
                        probe.remove();
                    }
                    return isDark + '|' + acc;
                };
                const emit = () => {
                    try { dioxus.send(readSystemState()); } catch (_) {}
                };
                const onVis = () => {
                    if (document.visibilityState === 'visible') emit();
                };
                window.addEventListener('focus', emit);
                document.addEventListener('visibilitychange', onVis);
                if (mql && mql.addEventListener) mql.addEventListener('change', emit);
                emit();
                dioxus.recv().finally(() => {
                    window.removeEventListener('focus', emit);
                    document.removeEventListener('visibilitychange', onVis);
                    if (mql && mql.removeEventListener) mql.removeEventListener('change', emit);
                });
                "#,
            );

            while let Ok(msg) = eval.recv::<String>().await {
                let want_acc = *auto_accent.peek();
                let want_mode = *mode_preference.peek() == ThemePreference::Auto;
                if *watcher_gen.peek() != next_gen || (!want_acc && !want_mode) {
                    let _ = eval.send(true);
                    break;
                }
                let (dark_flag, acc_part) = msg.split_once('|').unwrap_or(("", ""));
                if want_mode {
                    let resolved_mode = detect_system_theme_mode().or(match dark_flag {
                        "1" => Some(ThemeMode::Dark),
                        "0" => Some(ThemeMode::Light),
                        _ => None,
                    });
                    if let Some(next_m) = resolved_mode {
                        if *mode.peek() != next_m {
                            mode.set(next_m);
                        }
                    }
                }
                if want_acc {
                    let bridged_hex = acc_part
                        .strip_prefix("bridge:")
                        .and_then(parse_css_color_to_hex);
                    let css_hex = acc_part
                        .strip_prefix("css:")
                        .and_then(parse_css_color_to_hex);
                    let resolved = bridged_hex.or_else(detect_system_accent_hex).or(css_hex);
                    if let Some(hex) = resolved {
                        if *system_accent_hex.peek() != Some(hex.clone()) {
                            system_accent_hex.set(Some(hex.clone()));
                        }
                        if *accent_hex.peek() != hex {
                            accent_hex.set(hex);
                        }
                    }
                }
            }
        });
    });

    let current_mode = (*mode.read()).as_str();
    let current_pref = (*mode_preference.read()).as_str();
    let is_auto_attr = if *auto_accent.read() { "true" } else { "false" };
    let gs = *surface.read();
    let density_str = gs.density.as_str();
    let transition_str = gs.transition.as_id();
    let palette = compute_accent_palette(&accent_hex.read());
    let platform_safe = if cfg!(target_os = "android") {
        "--cw-safe-top:max(env(safe-area-inset-top, 0px), 32px);--cw-safe-bottom:max(env(safe-area-inset-bottom, 0px), 16px);"
    } else {
        ""
    };
    let inline_vars = format!(
        "{}{}{}",
        palette.to_inline_css_vars(),
        gs.to_inline_css_vars(),
        platform_safe
    );
    let stylesheet = use_hook(embedded_stylesheet);

    rsx! {
        style { "{stylesheet}" }
        div {
            "data-cw-theme": "",
            "data-cw-mode": "{current_mode}",
            "data-cw-mode-pref": "{current_pref}",
            "data-cw-density": "{density_str}",
            "data-cw-transition": "{transition_str}",
            "data-cw-auto-accent": "{is_auto_attr}",
            "data-cw-reduced-motion": if *reduced.read() { "true" } else { "false" },
            class: "cw-root {class}",
            style: "{inline_vars}",
            onmounted: move |evt| viewport_el.set(Some(evt.data())),
            {children}
        }
    }
}
